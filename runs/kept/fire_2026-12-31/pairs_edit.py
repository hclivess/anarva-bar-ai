# after post_edit.py: three guards hold two places, 2 reaches apart, and step out as a body to meet what comes within 2 reaches
def ed(p,R):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in R: assert s.count(a)==1,(p,s.count(a),a[:90])
    for a,b in R: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
B='core-rs/src/brain/'
s=open(B+'team.rs',encoding='utf8',newline='').read().replace('\r\n','\n')
i=s.index("/// The stretch of the front line this guard holds, of those it drew"); j=s.index("/// The part of an ally's building at `at` that one of the `n` guards",i)
new='''/// The place on the front line this guard holds, of the stretches it drew (`line`: x, z, worth), with `n` guards on its side: the one it has,
/// while a stretch is drawn within `reach` of it. Else, while the others hold fewer places than there are pairs of guards, the stretch worth
/// most that is two reaches from theirs; else the place the fewest hold, the nearest to its `home` of those. As numbers, for the tape: `[x, z]`
/// or nothing.
///
/// It stays though another grows worth more, and two stand together. Counted over the last three real games on Salt Reef (v1a268, v1a265,
/// v1a260, 6:00-26:00, `one_front.py`): what took 100, 74 and 100% of the buildings lost had passed within 1,800 of one of two such places, and
/// within as much of a single one in 14, 59 and 8%. Three who go where it is worth more move 13 to 18 times each. Three who each stood
/// alone were beaten one by one: their side's army at 10:00 was 8,735 for 10,355 and 5,730 for 8,335 (practice games es_oa_1, es_oa_3).
/// Owner, 2027-01-01: "you already were supposed to have a standing front". Seen and taken in one hold of the book: our AIs think at once
/// (`claim`)
pub fn post(ally: i32, team: i32, frame: i32, n: f32, reach: f32, home: [f32; 2], line: &[[f32; 3]]) -> Vec<f64> {
    POSTS.with(|r| {
        let mut r = r.borrow_mut();
        let was = r.iter().find(|a| (a.0, a.1) == (ally, team)).map(|a| a.3);
        r.retain(|a| (0..=SILENT).contains(&(frame - a.2)) && (a.0, a.1) != (ally, team));
        let far = |a: [f32; 2], b: [f32; 2]| Vec3 { x: a[0], y: 0.0, z: a[1] }.d2(&Vec3 { x: b[0], y: 0.0, z: b[1] });
        // the places the others hold, those within a reach of each other as one, with how many hold it
        let mut held: Vec<([f32; 2], usize)> = Vec::new();
        for a in r.iter().filter(|a| a.0 == ally) {
            match held.iter_mut().find(|h| far(h.0, a.3) <= reach) {
                Some(h) => h.1 += 1,
                None => held.push((a.3, 1)),
            }
        }
        let drawn = || line.iter().map(|s| ([s[0], s[1]], s[2]));
        let own = was.and_then(|w| drawn().map(|s| s.0).filter(|s| far(*s, w) <= reach).min_by(|a, b| far(*a, w).total_cmp(&far(*b, w))));
        let new = || {
            let open = (held.len() as f32) < (n / 2.0).ceil();
            let free = drawn().filter(|s| open && held.iter().all(|h| far(h.0, s.0) > 2.0 * reach));
            free.max_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0)
        };
        let join = || held.iter().min_by(|a, b| a.1.cmp(&b.1).then(far(a.0, home).total_cmp(&far(b.0, home)))).map(|h| h.0);
        let Some(at) = own.or_else(new).or_else(join) else {
            return Vec::new();
        };
        r.push((ally, team, frame, at));
        at.map(f64::from).to_vec()
    })
}

'''
s=s[:i]+new+s[j:]
i=s.index("    /// Each guard holds its own stretch of the line and stays"); j=s.index("    }\n",i)+6
s=s[:i]+'''    /// Three guards hold two places of the line, apart, and each stays though another becomes worth more or its own is drawn a little off;
    /// the opposite: it does leave one that is no longer drawn
    #[test]
    fn a_guard_stays_at_its_stretch_of_the_line() {
        let (a, b, c) = ([1000.0, 1000.0, 900.0], [3000.0, 1000.0, 500.0], [5000.0, 1000.0, 300.0]);
        let near_a = [1900.0, 1000.0, 800.0];
        let at = |team: i32, frame: i32, line: &[[f32; 3]]| super::post(7701, team, frame, 3.0, 600.0, [0.0, 0.0], line);
        assert_eq!(at(1, 0, &[a, near_a, b, c]), [1000.0, 1000.0]);
        assert_eq!(at(2, 0, &[a, near_a, b, c]), [3000.0, 1000.0], "not the one beside another's");
        assert_eq!(at(3, 0, &[a, near_a, b, c]), [1000.0, 1000.0], "the third stands with the one nearest its home, not alone");
        let (b2, c2) = ([3100.0, 1100.0, 500.0], [5000.0, 1000.0, 9000.0]);
        assert_eq!(at(2, 300, &[a, b2, c2]), [3100.0, 1100.0], "it stays, though c is worth far more now");
        assert_eq!(at(2, 600, &[a, c2]), [5000.0, 1000.0], "its own is gone");
    }
'''+s[j:]
open(B+'team.rs','w',encoding='utf8',newline='').write(s.replace('\n','\r\n'))
ed(B+'army.rs',[("""        let post = if self.guarded.is_none() || self.army.line.is_empty() {
            None
        } else {
            let (ally, team, frame, reach) = (g.ally, g.team, g.frame, self.army.line_reach);""","""        let post = if let Some((_, n)) = self.guarded.filter(|_| !self.army.line.is_empty()) {
            let (ally, team, frame, reach, home) = (g.ally, g.team, g.frame, self.army.line_reach, [self.home.x, self.home.z]);"""),
('fold(format!("Anv_post {reach}"),','fold(format!("Anv_post {n} {reach} {} {}", home[0], home[1]),'),
("super::team::post(ally, team, frame, reach, &line))","super::team::post(ally, team, frame, n, reach, home, &line))"),
("""                [x, z] => Some(Vec3 { x: x as f32, y: 0.0, z: z as f32 }),
                _ => None,
            }
        };
        if post !=""","""                [x, z] => Some(Vec3 { x: x as f32, y: 0.0, z: z as f32 }),
                _ => None,
            }
        } else {
            None
        };
        if post !="""),
("""    /// Whether a foe at `at` is one for the body that holds a stretch of the front: what comes within its reach there. One with no
    /// stretch goes after any
    fn at_post(&self, at: Vec3) -> bool {
        self.army.hold_at.is_none_or(|p| p.d2(&at) <= self.army.line_reach)""","""    /// Whether a foe at `at` is one for the body that holds a stretch of the front: what comes within `reaches` of its reach there, one for
    /// a hunter sent alone and two for the whole body. One with no stretch goes after any
    fn at_post(&self, at: Vec3, reaches: f32) -> bool {
        self.army.hold_at.is_none_or(|p| p.d2(&at) <= reaches * self.army.line_reach)"""),
("self.at_post(*p))","self.at_post(*p, 1.0))"),("self.at_post(b.1))","self.at_post(b.1, 2.0))")])
ed('core-rs/src/play.rs',[("""                let (reach, line) = told.split_first().map_or((0.0, &[][..]), |x| (*x.0, x.1));
                let got = crate::brain::team::post(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, reach, line.as_chunks::<3>().0);""","""                let (head, line) = told.split_at(told.len().min(4));
                let [n_guards, reach, x, z] = head.try_into().unwrap_or([0.0; 4]);
                let got = crate::brain::team::post(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, n_guards, reach, [x, z], line.as_chunks::<3>().0);""")])
