p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
a="            let mut v = pick(&|d: &Def| d.is_mex());\n            v.extend(labs());\n            // and the lab whose constructors put up a richer extractor"
assert s.count(a)==1, s.count(a)
b='''            let mut v = pick(&|d: &Def| d.is_mex());
            v.extend(labs());
            // - and the energy converters turn into metal: a side short of metal grows on it as on extractors, and the value
            // says which. Left out, 132 of the grower's looks 8:00-16:00 held no generator (practice li_1), 29 turbines by
            // 20:00 to Liduric's 95 with 74 converters (`ours-bar` team 0)
            if grows_on_energy(eco.e_floor, thrown_e) {
                v.extend(pick(&is_energy));
            }
            // and the lab whose constructors put up a richer extractor'''
s=s.replace(a,b)
i=s.index("fn weighs_converter"); j=s.rfind("\n\n",0,i)+2
s=s[:j]+'''/// Whether more energy is an answer to metal short: converters can be had (`floor`, metal an energy) and none of it is thrown
/// away yet. What is thrown away is answered by the converters themselves (`weighs_converter`), and more of it is no metal
fn grows_on_energy(floor: f32, thrown_e: f32) -> bool {
    floor > 0.0 && thrown_e <= 0.0
}

#[cfg(test)]
mod grows_tests {
    use super::grows_on_energy;

    /// Practice li_1, 8:00-16:00: metal short, no energy thrown away, converters to be had: a turbine is weighed. The
    /// opposite: energy thrown away already (v1a210's 70 Fusion Reactors), and no converter to be had
    #[test]
    fn metal_short_is_answered_with_energy_too() {
        assert!(grows_on_energy(0.017, 0.0));
        assert!(!grows_on_energy(0.017, 900.0));
        assert!(!grows_on_energy(0.0, 0.0));
    }
}

'''+s[j:]
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
