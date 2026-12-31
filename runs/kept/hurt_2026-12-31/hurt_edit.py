exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/army.rs',[
("            let gap: Vec<f32> = armed.iter().map(|a| a.1.d2(&rpos)).collect();\n","""            let gap: Vec<f32> = armed.iter().map(|a| a.1.d2(&rpos)).collect();
            // each of them by the health it has, as are our hunters below (`stands_for`)
            let whole: Vec<f32> = armed
                .iter()
                .map(|a| self.world.enemies.get(&a.5).zip(self.def(a.0)).map_or(1.0, |(e, d)| stands_for(self.world.enemy_hp(e, d), d.health)))
                .collect();
            let whole = &whole;
"""),
("                        (w > 0.0).then_some((id, w))\n                    })\n                    .collect::<Vec<_>>();\n                super::econ::merge_kinds(&of)\n            };\n            // whom that counts,","                        (w > 0.0).then_some((id, w * whole[n]))\n                    })\n                    .collect::<Vec<_>>();\n                super::econ::merge_kinds(&of)\n            };\n            // whom that counts,"),
("                let us = super::econ::merge_kinds(&cands[..k].iter().map(|p| (p.2.id, 1.0)).collect::<Vec<_>>());\n                let them = pack(cands, k);\n","""                let us = cands[..k].iter().map(|p| (p.2.id, self.world.own.get(&p.0).map_or(1.0, |o| stands_for(o.hp, p.2.health))));
                let us = super::econ::merge_kinds(&us.collect::<Vec<_>>());
                let them = pack(cands, k);
"""),
("/// What the goals out cost that a new one of","""/// How many whole units of its kind one with `hp` of its `health` fights as: it deals the same until it dies, and dies that much sooner. A
/// side's strength is the root of damage times health, and goes with its number, so the root of the share (0: never read, whole). Weighed
/// whole, their Commander at 13 % and 4 % health was `no win` for a Thug and for seven of ours beside it: `them=786`, `them=2308` against
/// 1,376 (v1a257 6:55, 16:19; won at 16:42, when it had walked on into them)
fn stands_for(hp: f32, health: f32) -> f32 {
    if hp > 0.0 && health > 0.0 { (hp / health).min(1.0).sqrt() } else { 1.0 }
}

/// What the goals out cost that a new one of"""),
("    /// v1a256 30:00-42:00: a party of 5 with 400 s","""    /// v1a257 16:19: their Commander at 4 % of its health is beaten by the seven that a whole one beats, 2,308 to 1,376. The opposites: at half
    /// its health it isn't, nor by hunters at 4 % themselves, and one whose health was never read counts whole
    #[test]
    fn a_wounded_foe_is_weighed_by_the_health_it_has() {
        let (us, them) = (1376.0, 2308.0);
        assert!(us > them * super::stands_for(0.04 * 3700.0, 3700.0));
        assert!(us < them * super::stands_for(0.5 * 3700.0, 3700.0));
        assert!(us * super::stands_for(40.0, 1000.0) < them * super::stands_for(0.04 * 3700.0, 3700.0));
        assert_eq!(super::stands_for(0.0, 3700.0), 1.0);
    }

    /// v1a256 30:00-42:00: a party of 5 with 400 s"""),
])
