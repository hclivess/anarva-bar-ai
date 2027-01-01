# generators ranked by the metal a builder has gained by the horizon, each second later lost
import re
p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
i=s.index("/// A generator a builder could raise"); j=s.index("#[derive(Debug, Clone)]\npub struct Pick {")
s=s[:i]+'''/// A generator a builder could raise: its value, what each second it stands later loses of it, the walk there and its build (seconds)
#[derive(Debug, Clone, Copy)]
struct Generator {
    value: f32,
    late: f32,
    walk: f32,
    build: f32,
}

/// Which of several generators a builder gains most by until the horizon, raising one after another from one walk: each starts a
/// build later than the one before and loses what it would have made by then. Energy is metal through a converter, short of it or
/// not (owner: "not having it finished earlier means losing metal directly"). Counted only as far as a shortage went, one of each
/// was weighed and the Solar, quicker up at twice the metal, won: 54 of 55 picks of a Solar or an Advanced Solar had no wind
/// generator on the list (practice pf_1, wind 10.6)
fn best_generator(all: &[Generator]) -> usize {
    let row = |x: &Generator| {
        let step = (x.late * x.build).max(f32::EPSILON);
        let n = (x.value / step).floor() + 1.0;
        (n * x.value - step * n * (n - 1.0) / 2.0) / (1.0 + x.late * x.walk / x.value.max(f32::EPSILON))
    };
    (0..all.len()).max_by(|&i, &k| row(&all[i]).total_cmp(&row(&all[k]))).unwrap_or(0)
}

#[cfg(test)]
mod generator_tests {
    use super::{best_generator, Generator};

    /// A generator worth `gross` until 870 s less its cost
    fn kind(gross: f32, cost: f32, walk: f32, build: f32) -> Generator {
        Generator { value: gross - cost, late: gross / (870.0 - walk - build), walk, build }
    }

    /// Salt Reef's wind: a Solar makes 20 for 155 metal in 27 s, a wind generator 10.6 for 52 in 21 s. Worth little each, the
    /// cheap one gains more; worth much, a second earlier is worth more than the price and the quicker one does. No wind: the Solar
    #[test]
    fn what_stands_sooner_is_weighed_against_its_price() {
        let (solar, wind) = (|w: f32| kind(20.0 * w, 155.0, 12.0, 27.0), |w: f32| kind(10.6 * w, 52.0, 13.0, 21.0));
        assert_eq!(best_generator(&[solar(18.0), wind(18.0)]), 1);
        assert_eq!(best_generator(&[solar(500.0), wind(500.0)]), 0);
        assert_eq!(best_generator(&[solar(18.0), kind(2.0 * 18.0, 30.0, 13.0, 21.0)]), 0);
    }
}

'''+s[j:]
i=s.index("                Some((i, Generator { er: energy_rate"); j=s.index("            let mut i = 0;\n",i)
s=s[:i]+'''                let d = self.def(p.def)?;
                // its price comes back on top: only what it makes is lost by standing later
                let made = p.value + d.cost_m * eco.p_m + d.cost_e * eco.e_worth();
                Some((i, Generator { value: p.value, late: made / (h - p.busy).max(1.0), walk, build: p.busy - walk }))
            })
            .collect();
        if gens.len() > 1 {
            let best = best_generator(&gens.iter().map(|x| x.1).collect::<Vec<_>>());
'''+s[j:]
a='other_generator[{:.1}/s short={short:.0}]'; assert s.count(a)==1; s=s.replace(a,'other_generator[{:.1}/s]')
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
