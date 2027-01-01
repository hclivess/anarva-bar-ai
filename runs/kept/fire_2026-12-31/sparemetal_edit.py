p='core-rs/src/brain/jobs/energy.rs'; s=open(p,encoding='utf8',newline='').read(); assert '\r\n' in s; s=s.replace('\r\n','\n')
E=[("            let floor = spare_price(er, over, eco.e_floor);\n",
'''            // - and the metal it becomes is worth what an extractor's is (`Eco::p_m`), as its own cost is counted: left at one
            // for one, a turbine of 43 metal was charged 228 at `pM=4.72` and credited a fifth of what it brings (v1a268 T0
            // f=15047: wind `v=-36`, an extractor 409). By 14:00 our grower had 24 turbines, Liduric 72 (`ours-bar` team 0)
            let (floor, at_face) = (spare_price(er, over, eco.e_floor, eco.p_m), spare_price(er, over, eco.e_floor, 1.0));
'''),
("need(d.value(ev), ratio.max(floor)));","need(d.value(ev), ratio.max(at_face)));"),
("(useful * ratio.max(floor) + (er - useful) * floor) * left","(useful * ratio.max(at_face) + (er - useful) * at_face) * left"),
("lost * ratio.max(floor), tb);","lost * ratio.max(at_face), tb);"),
("/// and converted energy is worth `floor`: the converters to come take the overflow first, so only what it makes beyond that\nfn spare_price(er: f32, over: f32, floor: f32) -> f32 {\n    floor * (",
"/// and converted energy becomes `floor` metal, each worth `p_m`: the converters to come take the overflow first, so only what\n/// it makes beyond that\nfn spare_price(er: f32, over: f32, floor: f32, p_m: f32) -> f32 {\n    floor * p_m * ("),
('''        assert_eq!(spare_price(750.0, 1627.0, 0.017), 0.0);
        assert_eq!(spare_price(750.0, 0.0, 0.017), 0.017);
        assert!((spare_price(20.0, 2.0, 0.017) - 0.0153).abs() < 1e-6);
    }
''','''        assert_eq!(spare_price(750.0, 1627.0, 0.017, 1.0), 0.0);
        assert_eq!(spare_price(750.0, 0.0, 0.017, 1.0), 0.017);
        assert!((spare_price(20.0, 2.0, 0.017, 1.0) - 0.0153).abs() < 1e-6);
    }

    /// v1a268 T0 f=15047: with metal at 4.72 a turbine (43 metal and 175 energy, 10.7 a second, 972 s left) pays by what
    /// converters make of it, as an extractor is paid. The opposite: with its energy thrown away it pays nothing at any price
    #[test]
    fn converted_energy_is_paid_as_an_extractors_metal() {
        let pays = |over: f32, p_m: f32| 10.7 * 972.0 * spare_price(10.7, over, 0.017, p_m) > (43.0 + 175.0 * 0.017) * p_m;
        assert!(pays(0.0, 1.0) && pays(0.0, 4.72));
        assert!(10.7 * 972.0 * spare_price(10.7, 0.0, 0.017, 4.72) > 3.0 * 228.0);
        assert!(!pays(20.0, 4.72));
    }
''')]
for a,b in E: assert s.count(a)==1,(s.count(a),a[:60])
for a,b in E: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n'))
