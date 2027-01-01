# Edit: turning back costs what the builder earns in the time walked; a job's way counts the known foes at its site too, as safety does
def rd(p): return open(p,encoding='utf-8',errors='surrogateescape',newline='').read()
E='core-rs/src/brain/econ.rs'; s=rd(E); crlf='\r\n' in s; s=s.replace('\r\n','\n')
def sub(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:90]); s=s.replace(a,b)
sub('''                // it loses is what walking on into them and building there loses, the job with it (`way_met`, `way_loss`), and leaving puts its
                // job off by the walk to cover and back (`put_off`). Credited''','''                // it loses is what walking on into them and building there loses, the job with it (`way_met`, `way_loss`), and leaving costs
                // what it earns in the time it walks to cover and back (`turn_back`). Credited''')
sub('''                        (super::put_off("job", o.task_v, 2.0 * t_go, self.horizon(g)), way_loss(''','''                        (turn_back(o.task_v, self.travel_secs(g, d, o.pos, p) + stand, 2.0 * t_go), way_loss(''')
sub('''/// The share of a builder of `health` that `dmg` of fire on the way''','''/// What a builder on its way to a job worth `v`, `secs` of walk and work from done, gives up by `away` seconds of walk to cover and back:
/// what it earns a second, for as long. Told as its job put off by that much of the horizon, 36 s to cover cost 4 % of the job, so nearly any
/// foe heading its way turned it round, and the choice sent it again: 241 flights in four practice games from 12:00 to 20:00, 46 hours...
fn turn_back(v: f32, secs: f32, away: f32) -> f32 {
    v.max(0.0) * away / secs.max(1.0 / FPS)
}

/// The share of a builder of `health` that `dmg` of fire on the way''')
sub(''' 241 flights in four practice games from 12:00 to 20:00, 46 hours...
''',''' half of the time its
/// dropped trips took (`qh` starts 1, 3, 4, 5, 12:00-20:00). In v1a268's map's start 4 #7240 went for one upgrade from 16:03 to 19:27 so and never
/// got there (owner: "walking costs time (energy and metal)")
''')
s=s.replace("In v1a268's map's start 4 #7240","In start 4 the Advanced Construction Bot #7240")
sub('''            let mut ways: Vec<(Vec3, (f32, f32, f32, f32, usize), f32)> = Vec::new();
''','''            let mut ways: Vec<(Vec3, (f32, f32, f32, f32, usize))> = Vec::new();
''')
sub('''                let (w, met) = match ways.iter().find(|w| w.0.d2(&p.pos) <= f32::EPSILON) {
                    Some(w) => (w.1, w.2),
                    None => {
                        let w = self.route_fire(g, b, o.pos, p.pos);
                        let met = self.way_met(g, b, b.health, (o.pos, p.pos), 0.0, &movers);
                        ways.push((p.pos, w, met));
                        (w, met)
                    }
                };
''','''                let w = match ways.iter().find(|w| w.0.d2(&p.pos) <= f32::EPSILON) {
                    Some(w) => w.1,
                    None => {
                        let w = self.route_fire(g, b, o.pos, p.pos);
                        ways.push((p.pos, w));
                        w
                    }
                };
                let tt = self.travel_secs(g, b, o.pos, p.pos);
                let tb = (p.busy - tt).max(0.0);
                // (the time it builds there with it, as its own safety reads the same foes once it is under way: told for the walk
                // alone, a site they stood at was met by nobody, and safety sent the builder off it a second later)
                let met = self.way_met(g, b, b.health, (o.pos, p.pos), tb, &movers);
''')
sub('''                    p.note.push_str(&format!("[way_met={risk:.0} share={met:.2}]"));
                }
                let tt = self.travel_secs(g, b, o.pos, p.pos);
''','''                    p.note.push_str(&format!("[way_met={risk:.0} share={met:.2}]"));
                }
''')
sub('''                let tb = (p.busy - tt).max(0.0);
                let (secs, dmg, n)''','''                let (secs, dmg, n)''')
sub('''there. The walk is followed by `stand` seconds at its end: 0 for a job being priced, whose site is
    /// its own to price (`exposure`). One too far''','''there. The walk is followed by `stand` seconds at its end, the time it builds there: the choice of a
    /// job and the safety of one under way ask the same. One too far''')
sub('''share_met(by, HP), STAKE, V), put_off("job", V, 30.0, 453.0))''','''share_met(by, HP), STAKE, V), turn_back(V, 95.0 + 40.0, 30.0))''') if 'share_met(by, HP), STAKE, V), put_off' in s else sub('''(way_loss(share_met(by, HP), STAKE, V), put_off("job", V, 30.0, 453.0))''','''(way_loss(share_met(by, HP), STAKE, V), turn_back(V, 95.0 + 40.0, 30.0))''')
sub('''    /// The opposite: one light raider that passes, met as rarely''','''    /// `qh` start 4, 17:43: #7240 on its way to an upgrade worth 7,391, 138 s from done, its cover 36 s off: one in five to meet the foes
    /// that showed up is no reason to turn round. The opposite: with cover 5 s off it is
    #[test]
    fn a_far_cover_costs_more_than_a_small_risk() {
        let on = way_loss(0.2, 549.0, 7391.0);
        assert!(turn_back(7391.0, 138.0, 72.0) > on);
        assert!(turn_back(7391.0, 138.0, 10.0) < on);
    }

    /// The opposite: one light raider that passes, met as rarely''')
open(E,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if crlf else s)
print('ok')
