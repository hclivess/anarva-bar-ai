# Edit: who grows makes units while its side, with what each can still make in time, doesn't hold their army
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/team.rs',[
('''    wants_e: f32,
    e_sto: f32,
    /// the energy a second it sends''','''    wants_e: f32,
    e_sto: f32,
    /// the metal of its army, and of what it can still make before theirs is here (`can_make`)
    holds: f32,
    /// the energy a second it sends'''),
('''/// The needs of `team`'s allies as numbers, eight a team:''','''/// The needs of `team`'s allies as numbers, nine a team, the last its army and what it can add in time:'''),
('''x.wants_e, x.e_sto, gives].map''','''x.wants_e, x.e_sto, gives, x.holds].map'''),
('''/// The energy a second a player wants from its allies''','''/// The metal of fighters a player can still make in the `secs` their army needs to us: what its store and income hold of metal and of energy
/// (`has`: metal, energy), and no more than the build `power` of its labs and turrets puts in, a fighter taking `per` build time and
/// energy for each metal. Without a lab or a turret a full store makes nothing: v1a269's grower held 41,597 metal and lost with it
pub fn can_make(has: [f32; 2], power: f32, secs: f32, per: [f32; 2]) -> f32 {
    let built = power * secs / per[0].max(f32::EPSILON);
    let paid = if per[1] > 0.0 { has[1] / per[1] } else { f32::INFINITY };
    has[0].min(built).min(paid).max(0.0)
}

/// By how much our side holds their army (`theirs`): every player's fighters and what each can add before they are here. At 0 or more who
/// grows puts all into its economy, which makes more units later; under 0 it makes units until the gap is closed. Owner, 2027-01-02:
/// "the economy is never big enough... but you need to decide well when to go full eco and when to make units". v1a269: the three
/// guards had 3,137 against 1,599 at 4:00, 8,206 against 17,783 at 12:00, and the grower made none at either
pub fn hold_margin(ours: impl IntoIterator<Item = f32>, theirs: f32) -> f32 {
    ours.into_iter().sum::<f32>() - theirs
}

/// The energy a second a player wants from its allies'''),
('''pub fn grower_eats(cost: f32, room: f32) -> f32 {
    if room >= cost { 0.0''','''/// Nor while our side wouldn't hold without what the lab could make in time (`makes`, `margin`)
pub fn grower_eats(cost: f32, room: f32, makes: f32, margin: f32) -> f32 {
    if room >= cost && margin >= makes { 0.0'''),
('''grower_eats(500.0, 1600.0), 0.0);
        assert!(grower_eats(500.0, 499.0).is_infinite());
''','''grower_eats(500.0, 1600.0, 800.0, 900.0), 0.0);
        assert!(grower_eats(500.0, 499.0, 800.0, 900.0).is_infinite());
        assert!(grower_eats(500.0, 1600.0, 800.0, 700.0).is_infinite(), "we wouldn't hold without it");
'''),
('''        let wants_e = energy_wanted(''','''        // our army, and what our labs and turrets add to it before theirs is here
        let (mut power, mut sum, mut kinds) = (0.0f32, [0.0f32; 2], 0.0f32);
        let mut army = 0.0;
        for d in self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def)) {
            if self.is_fighter(d) && d.mobile {
                army += d.cost_m;
            } else if !d.mobile && d.build_speed > 0.0 {
                power += d.build_speed;
                for f in d.options.iter().filter_map(|&f| self.def(f)).filter(|f| d.factory && f.mobile && self.is_fighter(f)) {
                    sum = [sum[0] + f.build_time / f.cost_m.max(1.0), sum[1] + f.cost_e / f.cost_m.max(1.0)];
                    kinds += 1.0;
                }
            }
        }
        let warn = self.meet_secs().min(self.h);
        let has = [eco.m_cur + eco.m_inc * warn, eco.e_cur + eco.e_left(warn).max(0.0) * warn];
        self.can_make = if kinds > 0.0 { can_make(has, power, warn, [sum[0] / kinds, sum[1] / kinds]) } else { 0.0 };
        let holds = army + self.can_make;
        let wants_e = energy_wanted('''),
('''            e_sto: eco.e_sto,
            gives:''','''            e_sto: eco.e_sto,
            holds,
            gives:'''),
('''        let it = told.first() == Some(&1.0);
        if it != self.grower {
            self.grower = it;
            g.log(&format!("[ANV-ROLE] f={frame} {} secs={secs:.0} guards_h={:.0}", if it { "grows" } else { "guards" }, self.guard_h));
        }
''',''),
('''        let rows = seen.as_chunks::<8>().0;
''','''        let rows = seen.as_chunks::<9>().0;
        // it grows only while we hold, decided again each time its economy has news: units while we don't (`hold_margin`)
        let named = told.first() == Some(&1.0);
        let theirs = self.enemy_ctx().budget_m;
        self.hold_margin = hold_margin(rows.iter().map(|c| c[8] as f32).chain([holds]), theirs);
        let role = match (named, self.hold_margin >= 0.0) {
            (true, true) => "grows",
            (true, false) => "arms",
            _ => "guards",
        };
        if role != self.role {
            self.role = role;
            self.grower = role == "grows";
            g.log(&format!(
                "[ANV-ROLE] f={frame} {role} secs={secs:.0} guards_h={:.0} margin={:.0} theirs={theirs:.0} army={army:.0} can={:.0} power={power:.0}",
                self.guard_h, self.hold_margin, self.can_make
            ));
        }
'''),
('''                .as_chunks::<8>()
                .0
''','''                .as_chunks::<9>()
                .0
'''),
('''    /// v1a269 at 35:00: 33,000 metal idle beside''','''    /// v1a269: at 4:00 the guards held and growing was right, at 12:00 they didn't and it makes units; what can still be made in time lets
    /// it grow longer, and that hangs on the build power as much as on the metal
    #[test]
    fn the_grower_arms_when_its_side_does_not_hold() {
        assert!(hold_margin([3_137.0, 0.0], 1_599.0) > 0.0);
        assert!(hold_margin([8_206.0, 0.0], 17_783.0) < 0.0);
        let can = |power| can_make([41_597.0, 900_000.0], power, 70.0, [20.0, 12.0]);
        assert_eq!(can(0.0), 0.0, "a full store alone is no army");
        assert_eq!(can(3_000.0), 10_500.0);
        assert!(hold_margin([8_206.0, can(3_000.0)], 17_783.0) > 0.0);
        assert_eq!(can_make([41_597.0, 1_200.0], 3_000.0, 70.0, [20.0, 12.0]), 100.0, "nor without the energy");
    }

    /// v1a269 at 35:00: 33,000 metal idle beside'''),
])
go('core-rs/src/brain/mod.rs',[
('''    pub allies_lack_e: f32,
    /// The energy''','''    pub allies_lack_e: f32,
    /// Who we are for our side now: "grows", "arms" or "guards" (`share`); by how much our side holds their army, and the metal of fighters
    /// we can still make before it is here
    pub role: &'static str,
    pub hold_margin: f32,
    pub can_make: f32,
    /// The energy'''),
('''            allies_lack_e: 0.0,
''','''            allies_lack_e: 0.0,
            role: "guards",
            hold_margin: 0.0,
            can_make: 0.0,
'''),
])
go('core-rs/src/brain/econ.rs',[
('super::team::grower_eats(d.cost_m, room)','super::team::grower_eats(d.cost_m, room, self.can_make, self.hold_margin)'),
])
