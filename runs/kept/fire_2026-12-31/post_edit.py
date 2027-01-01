# run in the worktree's root: each guard holds one stretch of the front line and stays
def ed(p,R):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in R:
        assert s.count(a)==1,(p,s.count(a),a[:90])
    for a,b in R: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
B='core-rs/src/brain/'
ed(B+'team.rs',[("""    /// Which of our players leads its side's attack:""","""    /// The stretch of the front line each guard holds: ally side, team, frame last told, where (`post`)
    static POSTS: std::cell::RefCell<Vec<(i32, i32, i32, [f32; 2])>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Which of our players leads its side's attack:"""),
("""    GROW.with(|a| a.borrow_mut().clear());
""","""    GROW.with(|a| a.borrow_mut().clear());
    POSTS.with(|a| a.borrow_mut().clear());
"""),
("""/// The part of an ally's building at `at` that one of the `n` guards""","""/// The stretch of the front line this guard holds, of those it drew (`line`: x, z, worth): the one it has, while one is drawn within
/// `reach` of it, else the one worth most that no other guard holds within `reach`. None where the others hold them all. As numbers, for the
/// tape: `[x, z]` or nothing.
///
/// It stays though another grows worth more. Counted over the last three real games on Salt Reef (v1a268, v1a265, v1a260, 6:00-26:00,
/// `one_front.py`): three who stay move 4, 2 and 4 times each, and the raids that took 97, 70 and 95% of the buildings lost had passed one
/// of them; three who go where it is worth more move 18, 13 and 18 times and 89, 74 and 48% had. Owner, 2027-01-01: "you already were
/// supposed to have a standing front". Seen and taken in one hold of the book: our AIs think at once (`claim`)
pub fn post(ally: i32, team: i32, frame: i32, reach: f32, line: &[[f32; 3]]) -> Vec<f64> {
    POSTS.with(|r| {
        let mut r = r.borrow_mut();
        let was = r.iter().find(|a| (a.0, a.1) == (ally, team)).map(|a| a.3);
        r.retain(|a| (0..=SILENT).contains(&(frame - a.2)) && (a.0, a.1) != (ally, team));
        let at = |p: [f32; 2]| Vec3 { x: p[0], y: 0.0, z: p[1] };
        let far = |s: &[f32; 3], p: [f32; 2]| at([s[0], s[1]]).d2(&at(p));
        let free = || line.iter().filter(|s| !r.iter().any(|a| a.0 == ally && far(s, a.3) <= reach));
        let own = was.and_then(|w| free().filter(|s| far(s, w) <= reach).min_by(|a, b| far(a, w).total_cmp(&far(b, w))));
        let Some(s) = own.or_else(|| free().max_by(|a, b| a[2].total_cmp(&b[2]))) else {
            return Vec::new();
        };
        let held = [s[0], s[1]];
        r.push((ally, team, frame, held));
        held.map(f64::from).to_vec()
    })
}

/// The part of an ally's building at `at` that one of the `n` guards""")])
ed(B+'line.rs',[("""        self.army.line_at = Some(g.frame);
""","""        self.army.line_at = Some(g.frame);
        self.army.line_reach = cover;
""")])
ed(B+'army.rs',[("""    pub line_at: Option<i32>,
""","""    pub line_at: Option<i32>,
    /// how far to its side a fighter on the line stops a foe, as the line was last drawn
    pub line_reach: f32,
    /// the stretch our body holds while it guards the one of us who grows (`team::post`)
    pub hold_at: Option<Vec3>,
"""),
("""        self.line_up(g);
        self.time_part("army.line", tp);
""","""        self.line_up(g);
        self.take_post(g);
        self.time_part("army.line", tp);
"""),
("""    /// The tick's start: the members, the wedged,""","""    /// Which stretch of the front line our body holds (`Army::hold_at`), asked each time the line is looked at: one of our own while we guard
    /// the one of us who grows (`team::post`), none otherwise. The line was drawn and held by who was left over: in v1a268, 8:00-24:00,
    /// 31% of our fighters stood on it, in groups of 3 to 5, and its stretches worth most were empty 34% of the time
    fn take_post(&mut self, g: &mut Game) {
        if self.army.line_at != Some(g.frame) {
            return;
        }
        let post = if self.guarded.is_none() || self.army.line.is_empty() {
            None
        } else {
            let (ally, team, frame, reach) = (g.ally, g.team, g.frame, self.army.line_reach);
            let line: Vec<[f32; 3]> = self.army.line.iter().map(|s| [s.at.x, s.at.z, s.worth]).collect();
            let key = line.iter().flatten().fold(format!("Anv_post {reach}"), |k, v| format!("{k} {v}"));
            let _reader = crate::cause::Reader::new();
            match crate::tape::shared(g.id, &key, || super::team::post(ally, team, frame, reach, &line))[..] {
                [x, z] => Some(Vec3 { x: x as f32, y: 0.0, z: z as f32 }),
                _ => None,
            }
        };
        if post != self.army.hold_at {
            self.army.hold_at = post;
            let at = post.map_or("none".to_string(), |p| format!("{:.0},{:.0}", p.x, p.z));
            g.log(&format!("[ANV-FRONT] f={} holds {at} of {} reach={:.0}", g.frame, self.army.line.len(), self.army.line_reach));
        }
    }

    /// Whether a foe at `at` is one for the body that holds a stretch of the front: what comes within its reach there. One with no
    /// stretch goes after any
    fn at_post(&self, at: Vec3) -> bool {
        self.army.hold_at.is_none_or(|p| p.d2(&at) <= self.army.line_reach)
    }

    /// The tick's start: the members, the wedged,"""),
("""            .filter(|(id, _, _)| !self.army.hunt.values().any(|h| h == id))
            .filter(|(id, _, _)| !(at_ally""","""            .filter(|(id, _, _)| !self.army.hunt.values().any(|h| h == id))
            // who holds the front leaves it for nothing that doesn't come to it
            .filter(|(_, p, _)| self.at_post(*p))
            .filter(|(id, _, _)| !(at_ally"""),
("""                } else if let Some((_, p)) = best {
                    (p, "intercept")""","""                } else if let Some((_, p)) = best.filter(|b| self.at_post(b.1)) {
                    (p, "intercept")"""),
("""                    let kept = walk.map(|w| w.0);
""","""                    // who holds a stretch of the front stands there, whatever another is worth now (`team::post`)
                    let post = self.army.hold_at;
                    let kept = match post {
                        Some(p) => (0..front.len()).find(|&k| front[k].0.d2(&p) < 1.0),
                        None => walk.map(|w| w.0),
                    };
"""),
("""                    bare = front.is_none();
""","""                    bare = front.is_none() && post.is_none();
"""),
("""                    let front = front.map_or_else(
                        || falls_back(self.army.target.unwrap_or(c),""","""                    // and who holds a stretch steps back from it no farther than where we are the stronger
                    let front = front.filter(|_| post.is_none()).map_or_else(
                        || falls_back(post.or(self.army.target).unwrap_or(c),"""),
])
ed('core-rs/src/play.rs',[("""            // the fronts our allied AIs hold, and who holds them
            "shared" """,'''            // the stretch of the front line each guard holds
            "shared" if key.starts_with("Anv_post ") => {
                let told: Vec<f32> = key.split(' ').skip(1).map(|w| w.parse().unwrap_or(0.0)).collect();
                let (reach, line) = told.split_first().map_or((0.0, &[][..]), |x| (*x.0, x.1));
                let got = crate::brain::team::post(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, reach, line.as_chunks::<3>().0);
                std::iter::once(n(got.len() as f64)).chain(got.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\\t")
            }
            // the fronts our allied AIs hold, and who holds them
            "shared" ''')])
