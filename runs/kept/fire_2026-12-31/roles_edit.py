# on version oc: two guards hold a place each and hunt nothing, the third hunts
def ed(p,R):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in R: assert s.count(a)==1,(p,s.count(a),a[:90])
    for a,b in R: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
B='core-rs/src/brain/'
ed(B+'team.rs',[("""most that is two reaches from theirs; else the place the fewest hold, the nearest to its `home` of those. As numbers, for the tape: `[x, z]`
/// or nothing.
""","""most that is two reaches from theirs. Nothing for the guards left over: they hunt what raids our side (`Brain::hunt`), and who holds a place
/// hunts nothing. As numbers, for the tape: `[x, z]` or nothing.
"""),
("""/// It stays though another grows worth more, and two stand together. Counted""","""/// Owner, 2027-01-01, of two who hold the front and one who hunts raiders all over our side: "yes". Each guard that did both lost one of them:
/// hunts left 0 to 30% of its fighters at its place (es_oa_1, es_ob_1, es_oc_1, es_od_1), and a place kept first let 9 extractors
/// fall by 6:00 for 4, with the larger army at 12:00 (es_oe_1, 13,910 for 11,826).
///
/// It stays though another grows worth more. Counted"""),
("n: f32, reach: f32, home: [f32; 2], line","n: f32, reach: f32, line"),
("        // the places the others hold, those within a reach of each other as one, with how many hold it\n","        // the places the others hold\n"),
("""        let mut held: Vec<([f32; 2], usize)> = Vec::new();
        for a in r.iter().filter(|a| a.0 == ally) {
            match held.iter_mut().find(|h| far(h.0, a.3) <= reach) {
                Some(h) => h.1 += 1,
                None => held.push((a.3, 1)),
            }
        }
""","""        let held: Vec<[f32; 2]> = r.iter().filter(|a| a.0 == ally).map(|a| a.3).collect();
"""),
("held.iter().all(|h| far(h.0, s.0) > 2.0 * reach)","held.iter().all(|h| far(*h, s.0) > 2.0 * reach)"),
("""        let join = || held.iter().min_by(|a, b| a.1.cmp(&b.1).then(far(a.0, home).total_cmp(&far(b.0, home)))).map(|h| h.0);
        let Some(at) = own.or_else(new).or_else(join) else {""","""        let Some(at) = own.or_else(new) else {"""),
("""    /// Three guards hold two places of the line, apart, and each stays""","""    /// Of three guards two hold a place of the line each, apart, and the third none: it hunts. Each stays"""),
("3.0, 600.0, [0.0, 0.0], line);","3.0, 600.0, line);"),
("""        assert_eq!(at(3, 0, &[a, near_a, b, c]), [1000.0, 1000.0], "the third stands with the one nearest its home, not alone");
""","""        assert!(at(3, 0, &[a, near_a, b, c]).is_empty(), "the third holds none though c is free: it hunts");
"""),
("""        let free = a.members.iter().filter(|u| !a.away(u) ||""","""        // who holds a place lends none of its own to an ally's hunt or goal (`post`)
        let free = a.members.iter().filter(|_| a.hold_at.is_none()).filter(|u| !a.away(u) ||"""),
])
ed(B+'army.rs',[("let (ally, team, frame, reach, home) = (g.ally, g.team, g.frame, self.army.line_reach, [self.home.x, self.home.z]);","let (ally, team, frame, reach) = (g.ally, g.team, g.frame, self.army.line_reach);"),
('fold(format!("Anv_post {n} {reach} {} {}", home[0], home[1]),','fold(format!("Anv_post {n} {reach}"),'),
("n, reach, home, &line))","n, reach, &line))"),
("""            .members
            .iter()
            .filter(|u| !self.army.away(u))
            // (one on a hunt that stands is not free for another)""","""            .members
            .iter()
            // who holds a place on the front hunts nothing: the guard that holds none does (`team::post`)
            .filter(|u| self.army.hold_at.is_none() && !self.army.away(u))
            // (one on a hunt that stands is not free for another)"""),
("""Single hunters aren't held to it: held to one reach, they left the early raiders at our other extractors alone, and
    /// by 6:00 6 to 10 of those had fallen for 4 and 5 (practice games es_oa_1, es_oa_3, es_ob_1 against es_ha_1, es_ha_3)""","""The raiders elsewhere are the hunting guard's: left alone, 6 to 10 of our
    /// extractors had fallen by 6:00 for 4 and 5 (practice games es_oa_1, es_oa_3, es_ob_1 against es_ha_1, es_ha_3)""")])
ed('core-rs/src/play.rs',[("told.split_at(told.len().min(4));","told.split_at(told.len().min(2));"),("let [n_guards, reach, x, z] = head.try_into().unwrap_or([0.0; 4]);","let [n_guards, reach] = head.try_into().unwrap_or([0.0; 2]);"),("n_guards, reach, [x, z], line","n_guards, reach, line")])
