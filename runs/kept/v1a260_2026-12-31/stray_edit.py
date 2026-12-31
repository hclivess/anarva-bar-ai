exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
A='core-rs/src/brain/army.rs'
ed(A,[('''    /// - over the kinds its guns can hit alone: an anti-air bot is there for their aircraft, and set against all that walks it
    /// would read as next to nothing and no more be made
''','''    /// - over the kinds its guns can hit: an anti-air bot is there for their aircraft, and set against all that walks it would read
    /// as next to nothing and no more be made. What it lost to the rest was spent on that all the same (`stray`): left out,
    /// Crossbows read 10.21 with nothing lost to an aircraft, and anti-air took 35 % of the fighters' metal at 15:00-20:00 where
    /// it had 5 % (sim es_tr_1)
'''),
('''        let own: Vec<_> = own.into_iter().filter(|x| hits(x.0)).collect();
''','''        let (own, rest): (Vec<_>, Vec<_>) = own.into_iter().partition(|x| hits(x.0));
        let stray = rest.iter().map(|x| x.2).sum::<f32>();
'''),
("        trade_rel(&own, all, d.value(ev), &field)","        trade_rel(&own, stray, all, d.value(ev), &field)"),
("(`all`: destroyed, lost). `own` is its record with each of their kinds. One unit","(`all`: destroyed, lost). `own` is its record with each of their kinds it can hit, `stray` what it lost to those it can't, a cost of\n/// each pairing by the metal they field. One unit"),
("fn trade_rel(own: &[(i32, f32, f32)], all:","fn trade_rel(own: &[(i32, f32, f32)], stray: f32, all:"),
("own.iter().fold((0.0, 0.0), |s, x|","own.iter().fold((0.0, stray), |s, x|"),
("    let (mut ln, mut w) = (0.0f32, 0.0f32);\n    for &(t, m) in field {\n        let (took","    let w: f32 = field.iter().map(|x| x.1).sum();\n    let mut ln = 0.0f32;\n    for &(t, m) in field {\n        let (took"),
("rate(took, lost, kind) / army).max(f32::EPSILON).ln();\n        w += m;\n","rate(took, lost + stray * m / w.max(f32::EPSILON), kind) / army).max(f32::EPSILON).ln();\n"),
("    /// Four players' Thugs are one record:",'''    /// An anti-air bot that aircraft never hit but tanks killed is weighed by both: 900 of aircraft for 1,800 lost, in an army at 1, is
    /// half. The opposite: with nothing lost at all it reads over 1, so anti-air that works goes on being made
    #[test]
    fn what_it_lost_to_those_it_cant_hit_is_its_cost() {
        let at = |stray: f32| trade_rel(&[(1, 900.0, 0.0)], stray, (10_000.0, 10_000.0), 140.0, &[(1, 500.0)]);
        assert!((0.4..0.65).contains(&at(1800.0)), "{}", at(1800.0));
        assert!(at(0.0) > 2.0);
    }

    /// Four players' Thugs are one record:''')])
import re
t=open(A,encoding='utf8',newline='').read(); i=t.index("mod trade_tests {"); b=t[i:]
b=re.sub(r"(trade_rel\((?:&\[[^\]]*\]|&own), )(?=all|\(0\.0|\(10_000)",r"\g<1>0.0, ",b); open(A,'w',encoding='utf8',newline='').write(t[:i]+b)
