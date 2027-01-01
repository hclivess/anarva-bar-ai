# v1a268: goals at a few Wind Turbines told for the army beside them
p='core-rs/src/brain/army.rs'
raw=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in raw; s=raw.replace('\r\n','\n')
E=[("""            let floor = best.as_ref().map_or(0.0, |b| b.v);
            // one that comes first""","""            // (what was found is no bar to one that comes before it)
            let floor = best.as_ref().filter(|_| class[&md] >= best_class).map_or(0.0, |b| b.v);
            // one that comes first"""),
("""            // what `k` of them make of it a second: (value, worth and loss by the book, their time away, the loss forecast)
            let value = |k: usize| -> (f32, f32, f32, f32, f32, f32) {""","""            // what `k` of them make of it a second: (value, worth and loss by the book, their time away, the loss forecast), by the
            // buildings alone (`own`) or with those who come to hold it
            let value = |k: usize, own: bool| -> (f32, f32, f32, f32, f32, f32) {"""),
("                let gain = worth_f + fell;\n                let party_m","                let gain = worth_f + if own { 0.0 } else { fell };\n                let party_m"),
("""            let k = hunters_sent(fewest_that_win(k_most, |k| { let w = ask(k); w.1 > w.2 }), k_most, |k| value(k).0);
""","""            let fewest = fewest_that_win(k_most, |k| { let w = ask(k); w.1 > w.2 });
            let most = |own: bool| { let k = hunters_sent(fewest, k_most, |k| value(k, own).0); (k, value(k, own)) };
            // it comes before others only for what it is itself (`ranked`)
            let own = (class[&md] < REST).then(|| most(true)).filter(|x| x.1 .0 > 0.0);
            let class = if own.is_some() { class[&md] } else { REST };
            let (k, told) = own.unwrap_or_else(|| most(false));
"""),
("            let (v, worth, loss, held, loss_f, gain) = value(k);\n","            let (v, worth, loss, held, loss_f, _) = told;\n            let gain = worth_f + fell;\n"),
("            if v > floor {\n                let round = path.len()","            if ranked((class, v), best.as_ref().map(|b| (best_class, b.v))) {\n                let round = path.len()"),
("                best_class = class[&md];\n","                best_class = class;\n"),
("""them={b:.0} hp={:.0} field={}/{}",
                        mdef.name,""","""them={b:.0} hp={:.0} field={}/{} class={class}",
                        mdef.name,"""),
("""/// What a goal pays a second over its `t`: its gain""","""/// The place in the doctrine of what comes after their energy and their build power (`Def::doctrine`)
const REST: u8 = 2;

/// Whether a goal (its place in the doctrine, what it pays a second) is taken before the `best` so far: one that pays, of an earlier place,
/// or of the same and more. Energy and build power have their place only where the buildings themselves pay for what taking them
/// costs, and by that alone; else the goal is one among the rest, with the army that holds it. Owner, 2027-01-01: "if theres a clumped
/// army next to 4 turbines at 28 minutes, it may not be ideal to attack those turbines". With any turbine before all else, none of 13
/// attacks of v1a268 (16:39-36:46) went where more than 1 % of their energy stood, and 26 to 35 % stood in one place each time
fn ranked(goal: (u8, f32), best: Option<(u8, f32)>) -> bool {
    goal.1 > 0.0 && best.is_none_or(|b| goal.0 < b.0 || goal.0 == b.0 && goal.1 > b.1)
}

#[cfg(test)]
mod ranked_tests {
    use super::{ranked, REST};

    /// v1a268 32:26: the turbines beside an army pay for nothing themselves, so they are one of the rest, and a block of reactors that
    /// pays comes first, found before or after. The opposite: among the rest what pays more a second is taken, and what loses never is
    #[test]
    fn energy_comes_first_only_where_it_pays_itself() {
        let (turbines, reactors) = ((REST, 20.0), (0, 8.0));
        assert!(ranked(reactors, Some(turbines)) && !ranked(turbines, Some(reactors)));
        assert!(ranked((0, 9.0), Some(reactors)) && !ranked((1, 50.0), Some(reactors)));
        assert!(ranked((REST, 21.0), Some(turbines)) && !ranked((REST, 19.0), Some(turbines)));
        assert!(ranked(turbines, None) && !ranked((0, -1.0), None));
    }
}

/// What a goal pays a second over its `t`: its gain"""),
]
bad=[(s.count(a),a[:70]) for a,_ in E if s.count(a)!=1]; assert not bad,bad
for a,b in E: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('written')
