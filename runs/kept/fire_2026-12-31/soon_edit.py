import sys
p=(sys.argv[1] if len(sys.argv)>1 else '.')+'/core-rs/src/brain/army.rs'
s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
ours='''        let ours: Vec<(Vec3, &Def)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .map(|o| (o.def, o.pos))
            .chain(self.world.ally_bld.values().copied())
            .filter_map(|(k, p)| self.def(k).filter(|d| !d.mobile).map(|d| (p, d)))
            .collect();
'''
i=s.index("    fn home_calls("); j=s.index(ours,i); s=s[:j]+s[j+len(ours):]
r("        foes.retain(|x| hit.get(&x.0).is_some_and(|l| f - l <= REDECIDE_FRAMES));\n",ours+'''        // - or those who can hit one by the next decision (`soon`): waiting for the first hit, what radar showed bought no time. Of v1a268's 16
        //   raids of 6:00-26:00 seven were seen 30 s and more before, with the heavier force of ours within 2,500 of six, and took
        //   12,776 metal there. Of 198 groups near our buildings in v1a264, 266 and 268, 77 % of those within 600 hit one in the next 60 s, 40 % of those within
        //   1,200, a quarter of those further off; whether they closed in told little (`who_hits.py`)
        foes.retain(|x| {
            hit.get(&x.0).is_some_and(|l| f - l <= REDECIDE_FRAMES) || ours.iter().any(|b| soon(x.1.d2(&b.0), x.2.range_ground, x.2.speed))
        });
''')
r("/// What a call saves by being at the base","""/// Whether one of theirs `far` from a building of ours, with guns of this `range` and this `speed`, can have it in reach by our next decision
// along: straight over the ground, so a call comes early and never late where the way bends
fn soon(far: f32, range: f32, speed: f32) -> bool {
    far <= range + speed * REDECIDE_FRAMES as f32 / FPS
}

#[cfg(test)]
mod soon_tests {
    use super::soon;

    /// v1a268 20:03: a Blitz (speed 100, reach 180) 1,100 from our Fusion Reactor is there before our next decision. The opposites: one 2,000
    /// off is not, nor a slow Tzar (speed 40, reach 650) at 1,100, though at 1,000 its gun is
    #[test]
    fn a_raid_is_met_before_its_first_hit() {
        assert!(soon(1100.0, 180.0, 100.0));
        assert!(!soon(2000.0, 180.0, 100.0));
        assert!(!soon(1100.0, 650.0, 40.0));
        assert!(soon(1000.0, 650.0, 40.0));
    }
}

/// What a call saves by being at the base""")
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
