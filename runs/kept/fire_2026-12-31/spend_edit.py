# Edit: who grows makes fighters of the metal nothing under way still takes; a lab that only waits for energy is never eaten
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/team.rs',[
('''/// Whether a unit of this `cost` may be made by who grows: a fighter only of the metal its forecast would throw away (`spill`), as the
/// grower's army is its allies'; anything else as ever
pub fn grower_makes(fighter: bool, cost: f32, spill: f32) -> bool {
    !fighter || spill >= cost
}
''','''/// Whether a unit of this `cost` may be made by who grows: a fighter only of metal it has no work for, what is thrown away in the forecast (`spill`)
/// or what it holds beyond what the buildings begun still take (`held`, `owed`); anything else as ever. By the forecast alone every metal
/// held had a job to come: v1a269's grower stood with two Advanced Fusion Reactors, 41,597 of 41,600 metal and 1,780 metal of army
/// against 80,000 (35:00; owner: "will you start printing units with the two afus?")
pub fn grower_makes(fighter: bool, cost: f32, spill: f32, held: f32, owed: f32) -> bool {
    !fighter || spill.max(held - owed) >= cost
}

/// Whether an idle lab can go back into metal as far as its units say: one that only waits for energy makes units again as soon as that is
/// there. v1a269 24:46: the Experimental Gantry, done 2.5 s before, could pay no unit's energy that moment, was told worth nothing and
/// reclaimed by its own builder, 7,900 metal, while 12,400 energy a second were ten minutes off
pub fn lab_useless(refused_for_energy: bool) -> bool {
    !refused_for_energy
}
'''),
('''!grower_makes(true, 130.0, 0.0) && grower_makes(true, 130.0, 400.0) && grower_makes(false, 130.0, 0.0)''','''!grower_makes(true, 130.0, 0.0, 900.0, 900.0) && grower_makes(true, 130.0, 400.0, 0.0, 0.0) && grower_makes(false, 130.0, 0.0, 0.0, 0.0)'''),
('''    /// es_gr_1: 30 Construction Bots worth nothing''','''    /// v1a269 at 35:00: a full store is fighters, whatever is planned with it; what a reactor begun still takes is not
    #[test]
    fn a_growers_full_store_becomes_fighters() {
        assert!(super::grower_makes(true, 650.0, 0.0, 41_597.0, 9_700.0));
        assert!(!super::grower_makes(true, 650.0, 0.0, 5_000.0, 9_700.0));
    }

    /// v1a269 24:46: the Gantry refused for energy stays; the opposite: one whose units are all worth less than they cost may go
    #[test]
    fn a_lab_waiting_for_energy_is_not_eaten() {
        assert!(!super::lab_useless(true) && super::lab_useless(false));
    }

    /// es_gr_1: 30 Construction Bots worth nothing'''),
])
go('core-rs/src/brain/econ.rs',[
('''            picks.retain(|p| super::team::grower_makes(p.2 == "fighter", cost(p.1), eco.spill_m));
''','''            let frames = self.world.own.values().filter(|q| !q.done);
            let owed: f32 = frames.filter_map(|q| self.def(q.def).map(|d| d.cost_m * (1.0 - q.progress.clamp(0.0, 1.0)))).sum();
            picks.retain(|p| super::team::grower_makes(p.2 == "fighter", cost(p.1), eco.spill_m, eco.m_cur, owed));
'''),
('''            let grows = self.grower && d.factory;
            let least = least.filter(|_| !grows);
''','''            let grows = self.grower && d.factory;
            let waits = d.factory && !super::team::lab_useless(least.as_ref().is_some_and(|l| l.2 == "unpaid"));
            let least = least.filter(|_| !grows);
'''),
('''            let eaten = least.is_none_or(|l| lost < l.0) && lost.is_finite()''','''            if waits {
                lost = f32::INFINITY;
            }
            let eaten = least.is_none_or(|l| lost < l.0) && lost.is_finite()'''),
])
