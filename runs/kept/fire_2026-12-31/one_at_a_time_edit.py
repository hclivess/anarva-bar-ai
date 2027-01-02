# Edit: builders gather on the best building until it takes all the metal; a start that would only wait for metal loses nothing by it;
# a crew's builders help each other in the price of one more constructor
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b,n in subs: assert s.count(a)==n,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
R='core-rs/src/brain/'
go(R+'command.rs',[
('''    fn energy_work(&self, who: i32) -> Vec<(f32, f32, f32)> {
        // one row a frame: its builders' draws together against what it still takes
        let mut work: BTreeMap<(i32, u32), (f32, f32, f32)> = BTreeMap::new();
''','''    fn energy_work(&self, who: i32) -> Vec<(f32, f32, f32)> {
        self.work_begun(who, |d| d.cost_e).into_iter().map(|w| (w.0, w.1, w.2)).collect()
    }

    /// The same of either resource (`cost`), with whether it is a lab's unit: the lab goes on with the next
    pub(super) fn work_begun(&self, who: i32, cost: impl Fn(&crate::defs::Def) -> f32) -> Vec<(f32, f32, f32, bool)> {
        // one row a frame: its builders' draws together against what it still takes
        let mut work: BTreeMap<(i32, u32), (f32, f32, f32, bool)> = BTreeMap::new();
''',1),
('''or_insert((key, 0.0, w.cost_e * left));
            row.1 += w.cost_e * b.build_speed''','''or_insert((key, 0.0, cost(w) * left, w.mobile));
            row.1 += cost(w) * b.build_speed''',1),
('''fn rank(vpm: f32, left: f32, unit: bool) -> f32 {
    if unit { vpm } else { vpm / left }
}
''','''pub(super) fn rank(vpm: f32, left: f32, unit: bool) -> f32 {
    if unit { vpm } else { vpm / left }
}

/// The seconds a building begun now, drawing `draw` a second and ranked `key`, stands waiting for metal: the works `begun` (`work_begun`:
/// rank, draw, still to go in, whether a lab's) ranked before it are paid first (`priorities`), out of `held` and `inc` a second. A
/// lab goes on drawing, a building is over once paid. None while what comes in pays them all
pub(super) fn metal_wait(begun: &[(f32, f32, f32, bool)], key: f32, draw: f32, held: f32, inc: f32) -> f32 {
    let before = |w: &&(f32, f32, f32, bool)| w.0 > key;
    let labs: f32 = begun.iter().filter(before).filter(|w| w.3).map(|w| w.1).sum();
    let inc = (inc - labs).max(0.0);
    let (on, left) = begun.iter().filter(before).filter(|w| !w.3).fold((0.0, 0.0), |a, w| (a.0 + w.1, a.1 + w.2));
    let over = (inc - on).clamp(0.0, draw);
    if draw <= 0.0 || over >= draw || held >= left + draw && inc > 0.0 {
        return 0.0;
    }
    (left - held).max(0.0) / on.min(inc).max(f32::EPSILON) * (1.0 - over / draw)
}

#[cfg(test)]
mod metal_wait_tests {
    use super::metal_wait;

    /// `qh` start 7, 10:00: 28 metal a second and an empty store; an upgrade (640 metal) takes 9 a second from one builder. Beside three that
    /// stand before it the fourth waits; the opposites: beside one it doesn't, nor with a store that pays for all, nor for the best of them
    #[test]
    fn a_fourth_upgrade_only_waits() {
        let up = |key: f32| (key, 9.0, 600.0, false);
        let three = [up(3.0), up(4.0), up(5.0)];
        assert!(metal_wait(&three, 2.0, 9.0, 0.0, 28.0) > 50.0);
        assert_eq!(metal_wait(&three[..1], 2.0, 9.0, 0.0, 28.0), 0.0);
        assert_eq!(metal_wait(&three, 2.0, 9.0, 3000.0, 28.0), 0.0);
        assert_eq!(metal_wait(&three, 6.0, 9.0, 0.0, 28.0), 0.0);
    }

    /// One building many work on takes the income as three do
    #[test]
    fn one_building_with_a_crew_takes_it_all() {
        assert!(metal_wait(&[(3.0, 28.0, 600.0, false)], 2.0, 9.0, 0.0, 28.0) > 20.0);
    }
}
''',1),
])
go(R+'jobs/nano.rs',[
('''        let puts_off_by = |secs: f32| {
            lead.map_or((0.0, None), |l| {
''','''        // Begun now, the lead only waits for the metal the works before it take (`metal_wait`): a help over by then puts nothing off. Read as
        // paid from its first second, every builder began an upgrade of its own beside a metal store at 0: 2-4 under way at most looks, up to
        // 8, 70-128 s each, where Liduric has one at a time in 32 (ten practice games; owner: "upgrading more mexes at once?")
        let begun = self.work_begun(bid, |d| d.cost_m);
        let idle = lead.map_or(0.0, |l| {
            self.def(l.def).filter(|d| d.cost_m > 0.0 && d.build_time > 0.0).map_or(0.0, |d| {
                let key = crate::brain::command::rank(l.value / d.cost_m, 1.0, false);
                crate::brain::command::metal_wait(&begun, key, d.cost_m * b.build_speed / d.build_time, eco.m_cur, eco.m_inc)
            })
        });
        let puts_off_by = |secs: f32| {
            let secs = (secs - idle).max(0.0);
            lead.filter(|_| secs > 0.0).map_or((0.0, None), |l| {
''',1),
('''            let puts_off = lead.map_or(0.0, |l| (l.value.max(0.0) / h * (tt + with)).min(side));
            let help''','''            let puts_off = lead.map_or(0.0, |l| (l.value.max(0.0) / h * (tt + with - idle).max(0.0)).min(side));
            let help''',1) if False else ('''(l.value.max(0.0) / h * (tt + with)).min(side)''','''(l.value.max(0.0) / h * (tt + with - idle).max(0.0)).min(side)''',2),
('''            let others = (eco.spend_m - crew * per - o.spend).max(0.0);
''','''            // (the works ranked behind it give way to it: our priority switch pays the best first, `priorities`. Shared out evenly, a helper
            // on the best building was told to save little, the more so the more stood begun beside it)
            let vpm = self.world.own.values().filter(|u| holds(u)).map(|u| u.vpm).fold(0.0, f32::max);
            let key = crate::brain::command::rank(vpm, (1.0 - q.progress.clamp(0.0, 1.0)).max(f32::EPSILON), false);
            let behind: f32 = begun.iter().filter(|w| w.0 < key).map(|w| w.1).sum();
            let others = (eco.spend_m - crew * per - o.spend - behind).max(0.0);
''',1),
('''bp={:.0}+{crew:.0} t={tt:.0}+{with:.0} saved={saved:.1} off={puts_off:.0} short={short:.0}]",
                    ldef.name''','''bp={:.0}+{crew:.0} t={tt:.0}+{with:.0} saved={saved:.1} off={puts_off:.0} idle={idle:.0} short={short:.0}]",
                    ldef.name''',1),
])
go(R+'econ.rs',[
('''    secs: f32,
    opt: Option<i32>,
    spot: bool,
    price: f32,
}
''','''    secs: f32,
    /// of them, those of the build itself by one new constructor: what others help with
    build: f32,
    opt: Option<i32>,
    spot: bool,
    price: f32,
}
''',1),
('''/// Which jobs a crew takes until the horizon `h`: (builder, job, its gain, when it is begun). Our builders are free at `frees` (with
/// whether it takes no spot and its kind) and take''','''/// Which jobs a crew takes until the horizon `h`: (builder, job, its gain, when it is begun). Our builders are free at `frees` (with
/// whether it takes no spot, its kind and its build power against a new one's) and take''',1),
('''    frees: &[(f32, bool, i32)],
    able: impl''','''    frees: &[(f32, bool, i32, f32)],
    able: impl''',1),
('''frees.get(i).is_none_or(|&(_, no_spot, kind)|''','''frees.get(i).is_none_or(|&(_, no_spot, kind, _)|''',1),
('''        let at = free[i].max(t.pay(x.price) - x.secs);
''','''        let paid = t.pay(x.price);
        // - and those with nothing to do by then help it, as many as it takes to spend the metal as it comes: any builder helps with what
        // only an advanced one begins. Each built alone, 7-9 Advanced Construction Bots were bought by 12:00 on an empty metal store, the price
        // of 5-6 upgrades, beside 8-12 Construction Bots that could have helped; Liduric has 4 at 15:00 (ten practice games)
        let there = free[i] + (x.secs - x.build);
        let mut idle: Vec<usize> = (0..free.len()).filter(|&k| k != i && free[k] <= there).collect();
        idle.sort_by(|&a, &b| free[a].total_cmp(&free[b]));
        let (mut power, mut with) = (1.0, vec![i]);
        for k in idle {
            if there + x.build / power <= paid {
                break;
            }
            power += frees.get(k).map_or(1.0, |f| f.3);
            with.push(k);
        }
        let secs = x.secs - x.build + x.build / power;
        let at = free[i].max(paid - secs);
''',1),
('''        free[i] = at + x.secs.max(1.0 / FPS);
''','''        for &k in &with {
            free[k] = at + secs.max(1.0 / FPS);
        }
''',1),
('''secs, opt: Some(7), spot: true, price };''','''secs, build: 0.0, opt: Some(7), spot: true, price };''',1),
('''secs: 90.0, opt: Some(7), spot: true, price: 780.0 };''','''secs: 90.0, build: 0.0, opt: Some(7), spot: true, price: 780.0 };''',2),
('''&[(0.0, false, 2); 3]''','''&[(0.0, false, 2, 1.0); 3]''',1),
('''        let worth = |frees: &[(f32, bool, i32)], new: usize| -> f32 {''','''        let worth = |frees: &[(f32, bool, i32, f32)], new: usize| -> f32 {''',1),
('''        let brings = |frees: &[(f32, bool, i32)]| worth(frees, 1) - worth(frees, 0);
        assert!(brings(&[(20.0, false, 2)]) * 4.0 < brings(&[(20.0, false, 1)]), "{} {}", brings(&[(20.0, false, 2)]), brings(&[(20.0, false, 1)]));
        assert_eq!(worth(&[(20.0, true, 2)], 0), 0.0);
    }
''','''        let brings = |frees: &[(f32, bool, i32, f32)]| worth(frees, 1) - worth(frees, 0);
        let (ours, plain) = ([(20.0, false, 2, 1.0)], [(20.0, false, 1, 0.4)]);
        assert!(brings(&ours) * 4.0 < brings(&plain), "{} {}", brings(&ours), brings(&plain));
        assert_eq!(worth(&[(20.0, true, 2, 1.0)], 0), 0.0);
    }

    /// Ten practice games, 10:00: two advanced constructors, 40 metal a second, upgrades of 90 s of which 70 are work: eight plain ones
    /// beside them (kind 1, 0.4 of the power) that can help leave little for a third. The opposite: with nobody to help, it is worth much more
    #[test]
    fn the_cheap_ones_help_before_another_dear_one_is_bought() {
        let ups = [CrewJob { v: 3000.0, brings: 5.0, secs: 90.0, build: 70.0, opt: Some(7), spot: true, price: 780.0 }; 20];
        let brings = |plain: usize| {
            let mut frees = vec![(0.0, false, 2, 1.0); 2];
            frees.extend(vec![(0.0, false, 1, 0.4); plain]);
            let of = |n: usize| -> f32 { crew_takes(&ups, &frees, |kind, _| kind == 2, (n, 60.0, 536.0), (0.0, 40.0, 1.0), 900.0).iter().map(|t| t.2).sum() };
            of(1) - of(0)
        };
        assert!(brings(8) * 2.0 < brings(0), "{} {}", brings(8), brings(0));
    }
''',1),
('''        let frees: Vec<(f32, bool, i32)> = self
''','''        let frees: Vec<(f32, bool, i32, f32)> = self
''',1),
('''            ), no_spot.contains(&o.id), o.def))
''','''            ), no_spot.contains(&o.id), o.def, power(o.def)))
''',1),
('''                    .map(|(_, &(_, u, _))| (build, false, u)),
''','''                    .map(|(_, &(_, u, _))| (build, false, u, power(u))),
''',1),
('''        let no_spot = self.no_spot.borrow();
        let frees:''','''        let no_spot = self.no_spot.borrow();
        let power = |k: i32| self.def(k).map_or(0.0, |x| x.build_speed / cv.build_speed.max(f32::EPSILON));
        let frees:''',1),
('''            .map(|(i, j)| CrewJob { v: j.0, brings: j.1, secs: j.2, opt: j.3,''','''            .map(|(i, j)| CrewJob { v: j.0, brings: j.1, secs: j.2, build: j.3.and_then(|o| self.def(o)).map_or(0.0, |d| d.build_time / cv.build_speed.max(f32::EPSILON)).min(j.2), opt: j.3,''',1),
])
print('ok')
