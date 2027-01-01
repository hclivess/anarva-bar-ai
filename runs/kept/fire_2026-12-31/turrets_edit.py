def ed(p,E):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in E: assert s.count(a)==1,(p,s.count(a),a[:70])
    for a,b in E: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
N='core-rs/src/brain/jobs/nano.rs'
ed(N,[
("        let (on, lost) = crew(d.cost_m, rate, power, eco.spend_m, eco.m_inc, free);","        let (on, lost) = crew(d.cost_m, rate, power, eco.spend_m, eco.m_flow(), free);"),
("    /// What a turret of kind `d` at `at`, up `start` seconds from now, is worth to the buildings in its reach (`sooner_all`)\n    fn yard_worth(&self, eco: &Eco, d: &Def, at: crate::game::Vec3, start: f32, work: &[YardWork]) -> f32 {",
"    /// What a turret of kind `d` at `at`, up `start` seconds from now, is worth to the buildings in its reach (`sooner_all`), beside\n    /// those of its kind going up there already (`open`): they take the same works, so the next is worth what they leave\n    fn yard_worth(&self, eco: &Eco, d: &Def, at: crate::game::Vec3, start: f32, work: &[YardWork], open: &[crate::game::Vec3]) -> f32 {\n        let more = open.iter().filter(|p| p.d2(&at) <= d.build_distance).count() as f32;"),
("(w.left / k.max(f32::EPSILON), w.on / k.max(f32::EPSILON), w.from, w.rate)","(w.left / k.max(f32::EPSILON), w.on / k.max(f32::EPSILON) + more, w.from, w.rate)"),
("        // metal binds as it does on the whole: what we spend beside it, and what comes in, by the turret's own draw\n","        // metal binds as it does on the whole: what we spend beside it, and what comes in and lies in store, by the turret's own draw\n"),
("eco.spend_m / mean, eco.m_inc / mean, w) }","eco.spend_m / mean, eco.m_flow() / mean, w) }"),
("self.yard_worth(eco, d, lp, tt + tb, &work);","self.yard_worth(eco, d, lp, tt + tb, &work, &going);"),
("self.yard_worth(eco, d, w.at, start, &work);","self.yard_worth(eco, d, w.at, start, &work, &going);"),
("            let mut join: Option<((f32, f32), f32, Vec3, String)> = None;\n","            let going: Vec<Vec3> = open.iter().map(|f| f.0).collect();\n            let mut join: Option<((f32, f32), f32, Vec3, String)> = None;\n"),
("                joinable = true;\n","""                // - and only where one after another has both up sooner (`one_by_one`). Joined whatever stood beside it, the turrets of
                // practice el_ha_1 went up one at a time all game, 21 from 20:00 to 28:00 with 26,197 metal in store at 24:00, to
                // Liduric's 51 (`ours-bar` team 0)
                if !one_by_one(d.build_time, rest, b.build_speed, on, self.spare_bp(o.id, fp, d), d.build_speed, tt) {
                    continue;
                }
                joinable = true;
"""),
("                // one turret at a time while one is going up (owner, 2026-12-19: \"just saw you build 5 construction turrets\n                // at once.. if you build one by one in the earlier stages the rest gets build faster\"): no new site here\n",
"                // one turret at a time while that has both up sooner (owner, 2026-12-19: \"just saw you build 5 construction turrets\n                // at once.. if you build one by one in the earlier stages the rest gets build faster\"): no new site here\n"),
("/// The metal a second a turret of `power` draws on the works in its `reach` of `at`, the mean over their metal\n",
"""/// Whether a builder of `own` power, `tt` seconds away, had better join a turret going up than begin the next: of two turrets of
/// `work` build time, the seconds each is missing, summed, are fewer one after the other. The first has `rest` of its work left,
/// `on` the power of its builders, `spare` that of the turrets standing beside it, and `power` its own once it stands. With none
/// standing it is joined (owner: "especially if you have no other around until then"); with several, the next is begun
fn one_by_one(work: f32, rest: f32, own: f32, on: f32, spare: f32, power: f32, tt: f32) -> bool {
    let there = on + spare;
    if there <= 0.0 {
        return true;
    }
    let apart = rest * work / there + tt + work / (own + spare);
    let first = tt + (rest * work - there * tt).max(0.0) / (there + own);
    let joined = 2.0 * first + work / (there + own + power);
    joined < apart
}

/// The metal a second a turret of `power` draws on the works in its `reach` of `at`, the mean over their metal
"""),
("""mod crew_tests {
    use super::{crew, sooner_all};
""","""mod crew_tests {
    use super::{crew, one_by_one, sooner_all};

    /// The owner's Comet Catcher game, 2026-12-19: builders of 85 on a turret's 5,312 of work with none standing go one by one. The
    /// opposite: with five turrets standing beside it (practice el_ha_1 at 24:00), or the first nearly done, the next is begun
    #[test]
    fn turrets_go_up_one_by_one_only_while_few_stand() {
        assert!(one_by_one(5312.0, 1.0, 85.0, 85.0, 0.0, 200.0, 0.0));
        assert!(one_by_one(5312.0, 1.0, 85.0, 0.0, 0.0, 200.0, 20.0));
        assert!(!one_by_one(5312.0, 1.0, 85.0, 85.0, 1000.0, 200.0, 0.0));
        assert!(!one_by_one(5312.0, 0.1, 85.0, 85.0, 400.0, 200.0, 0.0));
    }
"""),
])
ed('core-rs/src/brain/econ.rs',[("    /// What an energy drawn or reclaimed is worth, in metal: its price while it is short (`p_e`), and never more than\n",
"""    /// The metal a second we can spend while the builders' plans run: the income, and the store spread over that time. Read off the
    /// income alone, more build power was worth nothing once spending met it, with 26,197 metal lying in store (el_ha_1 24:00)
    pub(crate) fn m_flow(&self) -> f32 {
        self.m_inc + self.m_cur.max(0.0) / self.run_plan.max(1.0)
    }

    /// What an energy drawn or reclaimed is worth, in metal: its price while it is short (`p_e`), and never more than
""")])
