# Edit: what can be made in time is paid by all we have but the upkeep: the building jobs wait for it
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/team.rs',[
('''        let has = [eco.m_cur + eco.m_inc * warn, eco.e_left(warn) * warn];
''','''        let has = [in_time(eco.m_cur, eco.m_inc, 0.0, warn), in_time(eco.e_cur, eco.e_inc, eco.e_upkeep, warn)];
'''),
('''/// By how much our side holds their army''','''/// What a store (`cur`, `inc` a second) pays for in `secs` when units come first: all of it but what stands must draw (`upkeep`), as every
/// building job can wait. Taken as what our jobs leave over, it was nothing at every look: the grower read `can=0` with 600 build power
/// beside it, armed at 1:54 and changed its mind every ten seconds from 13:20 (practice game el_ql_1)
fn in_time(cur: f32, inc: f32, upkeep: f32, secs: f32) -> f32 {
    (cur + (inc - upkeep) * secs).max(0.0)
}

/// By how much our side holds their army'''),
('''        assert_eq!(can_make([41_597.0, 1_200.0], 3_000.0,''','''        // el_ql_1 at 1:54: 150 build power, 73 s, its jobs taking all its energy: it can still make what the 90 short needs. Nothing to pay with,
        // nothing made
        let has = [in_time(100.0, 8.0, 0.0, 73.0), in_time(300.0, 110.0, 10.0, 73.0)];
        assert!(can_make(has, 150.0, 73.0, [20.0, 12.0]) > 500.0);
        assert_eq!(in_time(0.0, 20.0, 80.0, 73.0), 0.0);
        assert_eq!(can_make([41_597.0, 1_200.0], 3_000.0,'''),
])
