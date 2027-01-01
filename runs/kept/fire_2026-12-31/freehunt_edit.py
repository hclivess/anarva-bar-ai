# after pairs_edit.py: hunts are free again; only the body keeps to its place
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""            // who holds the front leaves it for nothing that doesn't come to it
            .filter(|(_, p, _)| self.at_post(*p, 1.0))
""",""),
("""    /// Whether a foe at `at` is one for the body that holds a stretch of the front: what comes within `reaches` of its reach there, one for
    /// a hunter sent alone and two for the whole body. One with no stretch goes after any
    fn at_post(&self, at: Vec3, reaches: f32) -> bool {
        self.army.hold_at.is_none_or(|p| p.d2(&at) <= reaches * self.army.line_reach)""","""    /// Whether a foe at `at` is one for the body that holds a stretch of the front: what comes within two reaches of it. One with no stretch
    /// goes after any. Single hunters aren't held to it: held to one reach, they left the early raiders at our other extractors alone, and
    /// by 6:00 6 to 10 of those had fallen for 4 and 5 (practice games es_oa_1, es_oa_3, es_ob_1 against es_ha_1, es_ha_3)
    fn at_post(&self, at: Vec3) -> bool {
        self.army.hold_at.is_none_or(|p| p.d2(&at) <= 2.0 * self.army.line_reach)"""),
("self.at_post(b.1, 2.0))","self.at_post(b.1))")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
