# practice hc, seeds 1 and 3: with "those there win" 1 of 3 and 2 of 4 set off; now the wait is weighed
p='core-rs/src/brain/army.rs'
raw=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in raw; s=raw.replace('\r\n','\n')
def cut(a,b,new):
    global s
    assert s.count(a)==1 and s.index(b,s.index(a))>0,a[:60]
    i=s.index(a); j=s.index(b,i); s=s[:i]+new+s[j:]
cut("            // enough of it stand at the stop: the time for the rest","            let stake: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.value(ev)).sum();\n            let beaten","""            // waiting on costs more than the rest would save: the time for them is over, and `raid_gather` sends those there on. The
            // late ones are told each next stop as they come idle, as they were
            if let Some(stop) = self.army.raid_leg.filter(|_| f < self.army.raid_until) {
                let near = |d: &Def| d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS;
                let ours: Vec<(i32, Vec3, f32)> = party.iter().filter_map(|m| self.def(m.2).map(|d| (m.2, m.1, near(d)))).collect();
                let there = fires_at(&ours, stop);
                let side = |us: &[(i32, f32)]| {
                    let worth: f32 = us.iter().filter_map(|k| self.def(k.0).map(|d| d.value(ev) * k.1)).sum();
                    (worth, self.force_of(us, &here).strength(), self.force_of(&here, us).strength())
                };
                let wait = (self.army.raid_until - f) as f32 / FPS;
                let idle: Vec<(f32, f32, f32)> =
                    there.iter().filter_map(|k| self.def(k.0).map(|d| (self.fighter_value(d).max(0.0) * k.1, d.value(ev) * k.1, wait))).collect();
                let idle = time_away(&idle, self.h, self.fought_record(f));
                if sets_off(side(&there), side(&us), idle) {
                    g.log(&format!(
                        "[ANV-RAIDP] f={f} enough n={:.0} of {} at ({:.0},{:.0}) for ({:.0},{:.0}): {wait:.0} s before the last was due idle={idle:.0}",
                        there.iter().map(|k| k.1).sum::<f32>(), party.len(), stop.x, stop.z, spot.x, spot.z
                    ));
                    self.army.raid_until = f;
                    self.due.push(super::Due::Gather);
                }
            }
""")
cut("/// Whether a party (kind, place, how near it stands there) goes on from its `stop`","#[cfg(test)]\nmod fires_at_tests {","""/// Whether those of a party that are at its stop go on without the rest: where they win, and what the rest would save them (each side as
/// worth, strength and the strength it meets, `even_loss`) is no more than the time they would stand there is worth (`idle`). Waited for to
/// the last, a Telchine just made at home held 90 to 138 fighters under a hill from 33:15 to 39:08, three times what stood against them,
/// while their army doubled and the base behind fell (v1a268). Sent on as soon as they won at all, 1 of 3 and 2 of 4 went, and two practice
/// games lost 43,000 metal of the guards' for 31,400 (`hc`, seeds 1 and 3)
fn sets_off(there: (f32, f32, f32), all: (f32, f32, f32), idle: f32) -> bool {
    let lost = |s: (f32, f32, f32)| s.0 * even_loss(s.1, s.2);
    there.1 > there.2 && lost(there) <= lost(all) + idle
}

""")
cut("    use super::{fires_at, sets_off};","    /// v1a264 116:22: a crowd","""    use super::{fires_at, sets_off};
    use crate::game::Vec3;

    /// v1a268 33:15: 90 of 144 stand at the stop for three more minutes, which cost more than the rest saves them. The opposite: 2 of 4
    /// raiders that would just win wait the minute for the others, and so does a large part that would lose
    #[test]
    fn an_attack_waits_no_longer_than_it_pays() {
        let (all, there) = ((80_000.0, 86_000.0, 28_500.0), (50_000.0, 54_000.0, 28_500.0));
        assert!(sets_off(there, all, 8_500.0));
        assert!(!sets_off(there, all, 300.0));
        assert!(!sets_off((200.0, 210.0, 200.0), (400.0, 420.0, 200.0), 10.0));
        assert!(!sets_off((50_000.0, 28_000.0, 28_500.0), all, 90_000.0));
    }

""")
s=s.replace("    use super::{fires_at, sets_off};\n    use crate::game::Vec3;\n","    use super::{fires_at, sets_off};\n    use crate::game::Vec3;\n",1)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('written')
