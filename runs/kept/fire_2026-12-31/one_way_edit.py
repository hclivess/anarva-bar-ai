# Edit: a player asks for energy or gives it, never both
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/team.rs',[
('''/// The energy a second a player wants from its allies: what''','''/// The energy a second a player wants from its allies, or under 0 what it can send them, never both: what'''),
('''a lack of 57 energy, while T0 had 41,599 to spare
pub fn energy_wanted(idle_m: f32, e_per_m: f32, span: f32, given: f32, over: f32) -> f32 {
    (idle_m * e_per_m / span.max(1.0) + given - over).max(0.0)
}''','''a lack of 57 energy, while T0 had 41,599 to spare.
/// Asked and sent by two sums, the poorest paid the richest: T2 with 20 energy a second of its own sent T0 50 to 142 while T0 sent it 12 to
/// 64 (practice game el_qk_4, 24:00 to 25:00)
pub fn energy_wanted(idle_m: f32, e_per_m: f32, span: f32, given: f32, over: f32) -> f32 {
    idle_m * e_per_m / span.max(1.0) + given - over
}'''),
('''            wants_e,
''','''            wants_e: wants_e.max(0.0),
'''),
('streams((over - self.given_e).max(0.0), &wants)','streams(-wants_e, &wants)'),
('''        assert_eq!(energy_wanted(33_000.0, 12.0, 60.0, 0.0, 7_000.0), 0.0);
''','''        assert_eq!(energy_wanted(33_000.0, 12.0, 60.0, 0.0, 7_000.0), -400.0, "it has enough itself, and 400 to send");
        // el_qk_4, T2: 183 given, 325 over in its forecast, its own idle metal unpaid: it sends nothing
        assert!(streams(-energy_wanted(2_900.0, 8.8, 60.0, 183.0, 325.0), &[(0, 1_100.0)]).is_empty());
'''),
])
