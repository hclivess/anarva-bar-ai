# v1a268 37:44: one Olympus "at hand" beat 11 to 21 attackers of the grower's base
import re
p='core-rs/src/brain/army.rs'
raw=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in raw; s=raw.replace('\r\n','\n')
E=[("""            // a gun of ours they can't get to before help is there fires, but takes none of their fire (`meets`): its health is no part of ours
            let reach = foe.iter().filter_map(|x| self.def(x.0)).map(|d| (d.range_ground, d.speed)).fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            let far: f32 = ours.iter().filter(|(p, d)| reaches(*p, d.id) && !meets(p.d2(&at), reach, now)).map(|x| x.1.health).sum();
""","""            // a gun of ours they don't reach fires, but takes none of their fire: its health is no part of ours. It wins no fight, it only
            // ends what they do after a while (`shot_down`)
            let reach = foe.iter().filter_map(|x| self.def(x.0)).map(|d| d.range_ground).fold(0.0, f32::max);
            let far = || ours.iter().filter(|(p, d)| reaches(*p, d.id) && p.d2(&at) > reach).map(|x| x.1);
            let ends = shot_down(foe.iter().filter_map(|x| self.def(x.0).map(|d| d.health * x.1)).sum(), far().map(|d| self.dps_vs(d, &foe)).sum());
            let far: f32 = far().map(|d| d.health).sum();
"""),
("home_first(&falls, now, after, rate * theirs, costs + to_take)","home_first(&falls, now, after.min(ends), rate * theirs, costs + to_take)"),
]
i=s.index("/// Whether a group with guns of `reach.0` walking `reach.1`"); j=s.index("#[cfg(test)]\nmod home_first_tests")
bad=[(s.count(a),a[:70]) for a,_ in E if s.count(a)!=1]; assert not bad,bad
s=s[:i]+"""/// When our guns they don't reach, `dps` a second together, have shot a group of `health` down: what it razes ends there. Held to win the
/// fight for the base where the group could have walked to them before help was there, one Olympus 2,000 and more off stood for "those at
/// hand win" against 11 with the army 60 s and more away: the farther our army, the safer the base read, and 78,143 metal fell (v1a268,
/// 38:00-40:00). Five Basilicas had held 39,260 metal of theirs so at 50:14 of v1a256
fn shot_down(health: f32, dps: f32) -> f32 {
    if dps > 0.0 { health / dps } else { f32::INFINITY }
}

"""+s[j:]
for a,b in E: s=s.replace(a,b)
a=s.index("    /// v1a256 50:14: a Basilica 4,000 off takes no hit"); b=s.index("    /// v1a255 19:23: fighters 1,500 off whose order ends")
s=s[:a]+"""    /// v1a268 37:44: an Olympus, 33 damage a second, needs a quarter of an hour for a group of 30,000 health, so help is called for what
    /// falls meanwhile. The opposite: two Sentries just out of a Grunt's reach end it before help is there, and nobody walks home
    #[test]
    fn a_gun_they_dont_reach_ends_a_raid_only_after_a_while() {
        let base = [(20.0, 5_000.0), (90.0, 20_000.0)];
        let saved = |ends: f32| home_first(&base, 60.0, f32::INFINITY.min(ends), 78_000.0, 3_000.0);
        assert_eq!(saved(shot_down(30_000.0, 33.0)), Some(20_000.0));
        assert_eq!(saved(shot_down(1_000.0, 100.0)), None);
        assert_eq!(saved(shot_down(1_000.0, 0.0)), Some(20_000.0));
        assert_eq!(Force { dps: 300.0, hp: 0.0 }.strength(), 0.0);
    }

"""+s[b:]
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('written')
