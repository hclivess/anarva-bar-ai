p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'; t=t.replace('\r\n','\n')
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:90]); t=t.replace(a,b)
r("    purse: (f32, f32),\n    h: f32,","    purse: (f32, f32, f32),\n    h: f32,")
r("held: purse.0.max(0.0), inc: purse.1.max(0.0), coming","held: purse.0.max(0.0), inc: (purse.1 * purse.2).max(0.0), coming")
r("t.coming.push((free[i], x.brings.max(0.0)));","t.coming.push((free[i], x.brings.max(0.0) * purse.2));")
r("A job is done no sooner than the purse (what is stored, what comes in a second) has paid","A job is done no sooner than the purse (what is stored, what comes in a second, our builders' share of it) has paid")
i=t.index("/// What our builders have for new work:"); j=t.index("/// What pays a crew's jobs one after another:",i)
t=t[:i]+"""/// The share of what comes in that is our builders', of today's income and of all a new job brings: what our standing labs don't
/// spend of it in the forecast (`Eco::lab_draw`). Counted whole, the purse told 29-69 metal-eq a second where 10-28 went into
/// buildings (a player, 10:00-20:00 of v1a254, 256 and 258): an upgrade paid for every 17 s, so each advanced constructor more
/// read as many upgrades more
fn builders_share(inc: f32, labs: f32) -> f32 {
    if inc > 0.0 { (1.0 - labs / inc).clamp(0.0, 1.0) } else { 0.0 }
}

"""+t[j:]
r("        let purse = builders_purse((eco.m_cur + eco.e_cur / ev, eco.m_inc + eco.e_inc / ev), eco.lab_draw);","        let all = eco.m_inc + eco.e_inc / ev;\n        let purse = (eco.m_cur + eco.e_cur / ev, all, builders_share(all, eco.lab_draw));")
r("purse={:.0}+{:.1} new={}\", purse.0, purse.1, out","purse={:.0}+{:.1}x{:.2} new={}\", purse.0, purse.1, purse.2, out")
r("(100.0, 8.0), 870.0)","(100.0, 8.0, 1.0), 870.0)"); r("(20000.0, 200.0), 870.0)","(20000.0, 200.0, 1.0), 870.0)"); r("(200.0, 8.0), 870.0)","(200.0, 8.0, 1.0), 870.0)")
r("(new, 40.0, 700.0), (100.0, 20.0), 700.0)","(new, 40.0, 700.0), (100.0, 20.0, 1.0), 700.0)")
r("super::builders_purse((100.0, 42.0), labs), 700.0)","(100.0, 42.0, super::builders_share(42.0, labs)), 700.0)")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
