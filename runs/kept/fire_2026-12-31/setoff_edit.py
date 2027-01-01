# v1a268: an attack waits for its last member no longer than it needs it to win
p='core-rs/src/brain/army.rs'
raw=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in raw; s=raw.replace('\r\n','\n')
E=[("""            let stake: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.value(ev)).sum();
            let beaten = odds > 0.0""","""            // enough of it stand at the stop: the time for the rest is over, and `raid_gather` sends those there on. The late ones
            // are told each next stop as they come idle, as they were
            if let Some(stop) = self.army.raid_leg.filter(|_| f < self.army.raid_until) {
                let near = |d: &Def| d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS;
                let ours: Vec<(i32, Vec3, f32)> = party.iter().filter_map(|m| self.def(m.2).map(|d| (m.2, m.1, near(d)))).collect();
                let wins = |us: &[(i32, f32)]| self.force_of(us, &here).strength() > self.force_of(&here, us).strength();
                if let Some(n) = sets_off(&ours, stop, wins) {
                    g.log(&format!(
                        "[ANV-RAIDP] f={f} enough n={n:.0} of {} at ({:.0},{:.0}) for ({:.0},{:.0}): {:.0} s before the last was due",
                        party.len(), stop.x, stop.z, spot.x, spot.z, (self.army.raid_until - f) as f32 / FPS
                    ));
                    self.army.raid_until = f;
                    self.due.push(super::Due::Gather);
                }
            }
            let stake: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.value(ev)).sum();
            let beaten = odds > 0.0"""),
("""#[cfg(test)]
mod fires_at_tests {
    use super::fires_at;
""","""/// Whether a party (kind, place, how near it stands there) goes on from its `stop` without those still on their way, and with how many:
/// where those there win (`wins`) against all that meets it from here on. Waited for to the last, a Telchine just made at home held
/// 90 to 138 fighters under a hill from 33:15 to 39:08, three times what stood against them, while their army doubled and the base
/// behind fell (v1a268). Too few to win wait on: strung out, each meets their guns alone (`line_up`)
fn sets_off(ours: &[(i32, Vec3, f32)], stop: Vec3, wins: impl Fn(&[(i32, f32)]) -> bool) -> Option<f32> {
    let there = fires_at(ours, stop);
    (!there.is_empty() && wins(&there)).then(|| there.iter().map(|k| k.1).sum())
}

#[cfg(test)]
mod fires_at_tests {
    use super::{fires_at, sets_off};

    /// v1a268 33:15: 90 of 144 stand at the stop and 80 are enough, so the one just made at home is not waited for; with 70
    /// there, or nobody, it is
    #[test]
    fn an_attack_goes_on_once_those_there_are_enough() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let party = |n: usize| -> Vec<(i32, Vec3, f32)> {
            (0..144).map(|i| (7, at(if i < n { 0.0 } else { 4000.0 }), 300.0)).collect()
        };
        let wins = |us: &[(i32, f32)]| us.iter().map(|k| k.1).sum::<f32>() >= 80.0;
        assert_eq!(sets_off(&party(90), at(0.0), wins), Some(90.0));
        assert_eq!(sets_off(&party(70), at(0.0), wins), None);
        assert_eq!(sets_off(&party(0), at(0.0), |_| true), None);
    }

""")]
bad=[a[:70] for a,_ in E if s.count(a)!=1]
assert not bad,bad
for a,b in E: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('written')
