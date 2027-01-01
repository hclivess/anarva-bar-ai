p='core-rs/src/brain/econ.rs'
s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
i=s.index('            jobs.push((v, rate, tt - build + tb, Some(opt), d.value(ev)));\n        }\n'); j=s.rindex('        for &opt in &cv.options {\n            let Some(d) = self.def(opt) else { continue };',0,i)
e=i+len('            jobs.push((v, rate, tt - build + tb, Some(opt), d.value(ev)));\n        }\n')
s=s[:j]+'''        // (one gap for all of them, the best first: `one_gap`)
        let kinds: Vec<(i32, f32, f32, f32, f32)> = cv
            .options
            .iter()
            .filter_map(|&opt| {
                let d = self.def(opt)?;
                let er = energy_rate(d, g);
                if d.mobile || er <= 0.0 || !d.weapons.is_empty() || d.factory {
                    return None;
                }
                let tt = straight(self.home) + build;
                Some((opt, er, tt, self.build_secs(eco, cv.build_speed, d), d.value(ev)))
            })
            .collect();
        let rates: Vec<f32> = kinds.iter().map(|k| k.1).collect();
        for (i, v) in one_gap(&rates, |i, had| {
            let (_, er, tt, tb, price) = kinds[i];
            let left = (h - tt - tb).max(0.0);
            // each second the lesser of its rate and the gap then (`Eco::e_gap_covered`), past what the better ones cover
            let useful = eco.e_gap_covered(tt + tb, left, had + er) - eco.e_gap_covered(tt + tb, left, had);
            lives(tt + tb) * (useful * pe + (er - useful) * eco.e_floor) * left - price - cv.value(ev) * (1.0 - lives(tt + tb))
        }) {
            let (opt, _, tt, tb, price) = kinds[i];
            // (each second it waits is a second of its energy lost; it holds the builder for its walk and its build)
            let rate = (v + price).max(0.0) / (h - tt - tb).max(f32::EPSILON);
            jobs.push((v, rate, tt - build + tb, Some(opt), price));
        }
'''+s[e:]
open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
