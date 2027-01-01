p='core-rs/src/brain/army.rs'
s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
i=s.index("            // a gun of ours they don't reach fires, but takes none"); j=s.index("            let ours_there =",i)
s=s[:i]+'''            // a gun of ours they don't reach fires, but takes none of their fire: its health is no part of ours, so it wins no fight (`out_of_reach`).
            // What it does to them meanwhile is in what a worth of them really takes (`rate`). As the time in which it ends the raid it was
            // told too soon: v1a268 20:09 replayed, 11 who would win for 1,849 stayed away from 22, as the guns were to end them first; 8,346 fell
            let reach = foe.iter().filter_map(|x| self.def(x.0)).map(|d| d.range_ground).fold(0.0, f32::max);
            let guns: Vec<(f32, f32)> = ours.iter().map(|(p, d)| (p.d2(&at), *d)).filter(|x| x.1.is_armed() && x.0 <= x.1.range_ground).map(|x| (x.0, x.1.health)).collect();
            let far = out_of_reach(&guns, reach);
'''+s[j:]
r("after.min(ends)","after")
i=s.index("/// When our guns they don't reach, `dps` a second together"); j=s.index("#[cfg(test)]\nmod home_first_tests",i)
s=s[:i]+'''/// The health of those of our `guns` (how far from the group, health) that a group with guns of this `reach` can't hit: no part of ours in the
/// fight for a base. Counted in it, one Olympus 2,000 and more off stood for "those at hand win" against 11 with the army 60 s and more
/// away, and 78,143 metal fell (v1a268, 38:00-40:00)
fn out_of_reach(guns: &[(f32, f32)], reach: f32) -> f32 {
    guns.iter().filter(|x| x.0 > reach).map(|x| x.1).sum()
}

'''+s[j:]
i=s.index("    /// v1a268 37:44: an Olympus, 33 damage a second"); j=s.index("    /// v1a255 19:23: fighters 1,500 off",i)
s=s[:i]+'''    /// v1a268 37:44: an Olympus 2,000 off a group that reaches 500 holds no base however much it can take, and 20:09 the same with two
    /// Eviscerators. The opposite: a Sentry among them stands in the fight with all it has
    #[test]
    fn a_gun_they_dont_reach_holds_no_base() {
        let far = out_of_reach(&[(2_000.0, 4_000.0), (300.0, 600.0)], 500.0);
        assert_eq!(far, 4_000.0);
        assert_eq!(Force { dps: 300.0, hp: 4_000.0 - far }.strength(), 0.0);
        assert!(Force { dps: 300.0, hp: 4_600.0 - far }.strength() > 0.0);
    }

'''+s[j:]
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
