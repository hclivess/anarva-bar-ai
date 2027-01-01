# a helper needs one of ours that can begin the job, and those we have help too
p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
import re
R=[
("    purse: (f32, f32, f32),\n    h: f32,\n) -> Vec<(usize, usize, f32, f32)> {","    purse: (f32, f32, f32),\n    h: f32,\n    (cv, power): (i32, &dyn Fn(i32) -> f32),\n) -> Vec<(usize, usize, f32, f32)> {"),
("""        let can = |i: usize| frees.get(i).is_none_or(|&(_, no_spot, kind)| !(x.spot && no_spot) && able(kind, x.opt));
        let Some(i) = (0..free.len()).filter(|&i| can(i)).min_by(|&a, &b| free[a].total_cmp(&free[b])) else { continue };
        let mut t = till.clone();
        let at = free[i].max(t.pay(x.price) - x.secs);
""","""        // - by one that can begin it, or by such a one and a helper together, whichever has it done first: a helper waits for the
        //   beginner, holds it for the job, and the two do it at the power of both. A helper's work counted as its own, and those we
        //   had as none, each new Butler found all of the work left: 41 by 18:00 beside 2 advanced constructors, 7 upgrades for 17
        //   (practice pa_1 against ha_1)
        let kind = |i: usize| frees.get(i).map_or(cv, |f| f.2);
        let goes = |i: usize| !(x.spot && frees.get(i).is_some_and(|f| f.1));
        let begins = |i: usize| goes(i) && able(kind(i), x.opt);
        let first = |f: &dyn Fn(usize) -> bool| (0..free.len()).filter(|&i| f(i)).min_by(|&a, &b| free[a].total_cmp(&free[b]));
        let Some(b) = first(&begins) else { continue };
        let secs = |p: f32| x.secs * power(cv) / p.max(f32::EPSILON);
        let alone = free[b] + secs(power(kind(b)));
        let helper = first(&|i| x.opt.is_some() && goes(i) && !begins(i) && power(kind(i)) > 0.0)
            .filter(|&i| free[i].max(free[b]) + secs(power(kind(b)) + power(kind(i))) < alone);
        let (i, from, took) = match helper {
            Some(i) => (i, free[i].max(free[b]), secs(power(kind(b)) + power(kind(i)))),
            None => (b, free[b], secs(power(kind(b)))),
        };
        let mut t = till.clone();
        let at = from.max(t.pay(x.price) - took);
"""),
("        free[i] = at + x.secs.max(1.0 / FPS);\n","        free[i] = at + took.max(1.0 / FPS);\n        free[b] = free[i];\n"),
("        let crew = |k: usize| crew_takes(&jobs, &frees, able, (k, build, cv.value(ev)), purse, h);","""        // (one that builds nothing helps nobody: a Rector)
        let power = |kind: i32| self.def(kind).map_or(0.0, |d| if d.options.is_empty() { 0.0 } else { d.build_speed });
        let crew = |k: usize| crew_takes(&jobs, &frees, able, (k, build, cv.value(ev)), purse, h, (cv.id, &power));"""),
]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
# the tests' calls: all of one kind and power
s=re.sub(r'(crew_takes\(&(?:ups|mex), &\[[^\]]*\](?:; 3\])?, \|_, _\| true, .*?)(, (?:870|700)\.0)\)',r'\1\2, (2, &|_| 1.0))',s)
a="(new, 40.0, 700.0), (100.0, 20.0, 1.0), 700.0).iter()"; assert s.count(a)==1
s=s.replace(a,"(new, 40.0, 700.0), (100.0, 20.0, 1.0), 700.0, (2, &|k| if k == 2 { 1.0 } else { 0.0 })).iter()")
t="#[cfg(test)]\nmod helped_tests {"; assert s.count(t)==1
s=s.replace(t,'''#[cfg(test)]
mod helper_tests {
    use super::{crew_takes, CrewJob};

    /// Six upgrades with the metal for all: beside one Advanced Construction Bot (kind 9, power 210) a Butler (1, 140) is worth work,
    /// a second one little beside it, for the one bot can begin one at a time (pa_1: 41 Butlers beside 2); with none it is worth nothing
    #[test]
    fn a_helper_needs_one_that_begins() {
        let jobs = [CrewJob { v: 1000.0, brings: 0.0, secs: 100.0, opt: Some(5), spot: false, price: 1.0 }; 6];
        let sum = |frees: &[(f32, bool, i32)], new: usize| -> f32 {
            let power = |k: i32| if k == 9 { 210.0 } else { 140.0 };
            crew_takes(&jobs, frees, |k, _| k == 9, (new, 0.0, 1.0), (1.0e6, 1.0e3, 1.0), 600.0, (1, &power)).iter().map(|t| t.2).sum()
        };
        let bot = (0.0, false, 9);
        assert_eq!(sum(&[], 1), 0.0);
        let (none, one, two) = (sum(&[bot], 0), sum(&[bot], 1), sum(&[bot], 2));
        assert!(one > none + 100.0, "{none} {one}");
        assert!(two - one < 1.0, "{one} {two}");
        // one we have already counts as the new one does
        assert!((sum(&[bot, (0.0, false, 1)], 0) - one).abs() < 1.0);
    }
}

'''+t)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
