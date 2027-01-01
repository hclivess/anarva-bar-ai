# foes at work on a building of ours are met where they stand
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("                let shares = (catch_share(&self.army.hunt_book, t, over), pack_share(&self.army.hunt_book, t, over, pt[2]));\n",
"""                // one that hits a building of ours is at work there: it is found where it stands, and those with it. The hunts
                // remembered are mostly of raiders that ran, and told 0.11-0.18 of the forty in the growing player's base would
                // be met, so nobody was sent while 58 buildings fell (v1a268, 20:00-21:00)
                let works = hit.get(&rid).is_some_and(|l| f - l <= REDECIDE_FRAMES);
                let shares = met_shares(works, || (catch_share(&self.army.hunt_book, t, over), pack_share(&self.army.hunt_book, t, over, pt[2])));
"""),
("        let tours: std::cell::RefCell<BTreeMap<i32, (f32, f32)>> = Default::default();\n","        let tours: std::cell::RefCell<BTreeMap<i32, (f32, f32)>> = Default::default();\n        // who of theirs hit a building of any of our four, and when\n        let hit = super::team::hitters_of(g).1;\n"),
("/// Whether `d` holds a building against raiders when no hunt is sent","""/// The chance to catch a raider and the share of its pack a hunt kills: all of both where it `works` at a building of ours, what
/// our hunts remember (`book`) where it is on its way
fn met_shares(works: bool, book: impl Fn() -> (f32, f32)) -> (f32, f32) {
    if works { (1.0, 1.0) } else { book() }
}

/// Whether `d` holds a building against raiders when no hunt is sent"""),
("    /// v1a268 20:41: a fighter beside the base is no reason","""    /// v1a268 20:41, the medians told: pack 10,066, what they raze 3,852, fight 7,501, time away 5,240. At work in the base they are
    /// fought; the opposite: on their way past it, remembered as raiders that run, they are not
    #[test]
    fn a_pack_at_work_is_met() {
        let goes = |works| {
            let (s, l) = at_share(193.0, 10_066.0, 3852.0, 193.0, 7501.0, 5240.0, met_shares(works, || (0.03, 0.11)));
            s > l
        };
        assert!(goes(true) && !goes(false));
    }

    /// v1a268 20:41: a fighter beside the base is no reason""")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:90])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
