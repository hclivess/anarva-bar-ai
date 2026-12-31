exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/econ.rs',[("        self.drop_late(bid, g, &mut out);\n        // what this builder's list holds","""        self.drop_late(bid, g, &mut out);
        // the generators all answer one shortage: the best kind for it stays (`best_generator`), beside the frames begun. One of
        // each was kept and the order search only ordered them, so Solars and wind generators took turns: ours stood 1.2 wind
        // generators in a row, the winners of seven recorded team games with that wind 7.5 (v1a258, `kept/wind_2026-12-31/rows.py`)
        let gens: Vec<(usize, Generator)> = out
            .iter()
            .enumerate()
            .filter(|(_, p)| p.what == "energy" && p.value > 0.0 && !self.world.own.values().any(|x| !x.done && x.def == p.def && x.pos.d2(&p.pos) < 1.0))
            .filter_map(|(i, p)| {
                let walk = self.travel_secs(g, b, o.pos, p.pos).min(p.busy);
                Some((i, Generator { er: energy_rate(self.def(p.def)?, g), value: p.value, walk, build: p.busy - walk }))
            })
            .collect();
        if gens.len() > 1 {
            let short = gens.iter().map(|x| eco.e_gap_mean(x.1.walk + x.1.build, h - x.1.walk - x.1.build)).fold(0.0, f32::max);
            let best = best_generator(&gens.iter().map(|x| x.1).collect::<Vec<_>>(), short);
            let mut i = 0;
            out.retain(|p| {
                let other = gens.iter().enumerate().any(|(k, x)| x.0 == i && k != best);
                i += 1;
                if other {
                    self.kind_why.borrow_mut().insert(p.def, format!("other_generator[{:.1}/s short={short:.0}]", p.value / p.busy.max(f32::EPSILON)));
                }
                !other
            });
        }
        // what this builder's list holds"""),
("#[derive(Debug, Clone)]\npub struct Pick {","""/// A generator a builder could raise: its energy a second, its value, the walk there and its build (seconds)
#[derive(Debug, Clone, Copy)]
struct Generator {
    er: f32,
    value: f32,
    walk: f32,
    build: f32,
}

/// Which of several generators answers `short` energy a second best: the most value a second of the builder with as many of the
/// kind as the shortage takes (one at least), in a row from one walk
fn best_generator(all: &[Generator], short: f32) -> usize {
    let rate = |x: &Generator| {
        let n = (short / x.er.max(f32::EPSILON)).max(1.0);
        n * x.value / (x.walk + n * x.build).max(f32::EPSILON)
    };
    (0..all.len()).max_by(|&i, &k| rate(&all[i]).total_cmp(&rate(&all[k]))).unwrap_or(0)
}

#[cfg(test)]
mod generator_tests {
    use super::{best_generator, Generator};

    /// v1a258, the median of 274 choices of a Solar with wind priced beside it (211 in 39 s, 160 in 34 s): for the Solar's 20
    /// energy two wind generators in a row are the better answer. The opposite: hardly any shortage, one of either does and
    /// the Solar is; little wind; and a shortage a Fusion Reactor's builders answer sooner than a field of wind generators
    #[test]
    fn a_row_is_weighed_against_one_large_generator() {
        let solar = Generator { er: 20.0, value: 211.0, walk: 12.0, build: 27.0 };
        let wind = Generator { er: 10.6, value: 160.0, walk: 13.0, build: 15.0 };
        assert_eq!(best_generator(&[solar, wind], 60.0), 1);
        assert_eq!(best_generator(&[solar, Generator { walk: 40.0, ..wind }], 5.0), 0);
        assert_eq!(best_generator(&[solar, Generator { er: 3.0, value: 10.0, ..wind }], 60.0), 0);
        let fusion = Generator { er: 750.0, value: 9000.0, walk: 12.0, build: 300.0 };
        assert_eq!(best_generator(&[solar, wind, fusion], 700.0), 2);
    }
}

#[derive(Debug, Clone)]
pub struct Pick {""")])
