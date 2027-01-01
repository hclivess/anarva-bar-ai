# left alone means without the fighters the hunt would send: only what stands holds a building
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
i=s.index("            let left_alone = |first: bool| -> Vec<(Stop, Vec3)> {"); j=s.index("            let alone = match looked.get(&rid) {",i); g=s[i:j]
def r(a,b):
    global g
    assert g.count(a)==1,(g.count(a),a); g=g.replace(a,b)
r("""                        .filter_map(|o| self.def(o.def).filter(|d| d.is_armed()).map(|d| (o.pos, d)))
""" if ".filter_map(|o| self.def(o.def).filter(|d| d.is_armed()).map(|d| (o.pos, d)))\n" in g and False else ".filter_map(|o| self.def(o.def).filter(|d| d.is_armed()).map(|d| (o.pos, d)))",".filter_map(|o| self.def(o.def).filter(|d| holds_unasked(d)).map(|d| (o.pos, d)))")
r("""                        match beaten {
                            false => Held::Open,
                            true if there.iter().any(|g| g.1.speed >= rd.speed) => Held::Ends,
                            true => Held::Round,
                        }
""","""                        if beaten { Held::Round } else { Held::Open }
""")
s=s[:i]+g+s[j:]
a="/// What a hunt saves and what it costs: the raider"; assert s.count(a)==1
s=s.replace(a,'''/// Whether `d` holds a building against raiders when no hunt is sent: an armed building does, a fighter only if it is sent, which is
/// what the hunt asks. Counted as holding it, the 35-51 fighters beside the growing player's base made all that would fall there 0 (the
/// median of 894 looks), so none was worth sending, and 58 buildings fell (v1a268, 20:00-21:00)
fn holds_unasked(d: &Def) -> bool {
    d.is_armed() && !d.mobile
}

'''+a)
a="    /// v1a268: lone scouts razed nothing of what they were told"; assert s.count(a)==1
s=s.replace(a,'''    /// v1a268 20:41: a fighter beside the base is no reason not to send it; the opposite, a tower there holds without being asked
    #[test]
    fn only_what_stands_holds_unasked() {
        let gun = || Def { weapons: vec![Default::default()], ..Default::default() };
        let (tower, fighter) = (gun(), Def { mobile: true, speed: 60.0, ..gun() });
        assert!(tower.is_armed() && super::holds_unasked(&tower));
        assert!(!super::holds_unasked(&fighter));
    }

'''+a)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
