# Edit: hunters stand till the last one is as near and go in together; no fighter guards another (hunt_goes replaces the guard on the last)
def rd(p): return open(p,encoding='utf-8',errors='surrogateescape',newline='').read()
A='core-rs/src/brain/army.rs';T='core-rs/src/brain/team.rs';M='core-rs/src/brain/mod.rs'
src={p:rd(p) for p in (A,T,M)}; crlf={p:'\r\n' in s for p,s in src.items()}
src={p:s.replace('\r\n','\n') for p,s in src.items()}
def sub(p,a,b):
    assert src[p].count(a)==1,(p,src[p].count(a),a[:90]); src[p]=src[p].replace(a,b)
def cut(p,a,z,b):
    s=src[p]; assert s.count(a)==1,(s.count(a),a[:80]); i=s.index(a); j=s.index(z,i); src[p]=s[:i]+b+s[j:]
sub(A,'''as last read: the raider, the hunter, where it stands (`go_in_together`)
    pub ally_on: Vec<(i32, Hunter, Vec3)>,
''','''as last read: the raider and the hunter (`go_in_together`)
    pub ally_on: Vec<(i32, Hunter)>,
    /// our hunters that stand till the last of their hunt is as near the raider as they are, and the frame each goes in (`hunters_go_in`)
    pub hunt_goes: BTreeMap<i32, i32>,
''')
sub(A,"(`raid_gather`), each\n        // hunter of such a raider but the one with the longest walk to it guards that one and goes in with it\n",
 "(`raid_gather`), each\n        // hunter of such a raider stands till the one with the longest walk is as near it, and all go in at once\n")
sub(A,'let mut with: BTreeMap<i32, i32> = BTreeMap::new();\n        let mut told_on','let mut with: BTreeMap<i32, f32> = BTreeMap::new();\n        let mut told_on')
sub(A,'''                        let guard = self.army.hunt_guard.get(&u).copied();
                        Some(Hunter { id: u, left, secs, held: guard.is_some() && self.order_stands(g, u), guard })
''','''                        Some(Hunter { id: u, left, secs, held: self.army.hunt_guard.contains_key(&u) && self.order_stands(g, u) })
''')
sub(A,'far.iter().filter_map(|h| self.world.own.get(&h.id).map(|o| h.row(e, o.pos))));','far.iter().map(|h| h.row(e)));')
sub(A,'go_in_together(&all, REDECIDE_FRAMES as f32 / FPS).into_iter()','go_in_together(&all, REDECIDE_FRAMES as f32 / FPS, tick).into_iter()')
cut(A,'            if let Some(&m) = with.get(&u) {\n                let was',"            let seen = self.world.enemies.get(&e).is_some_and(|x| x.los || x.radar);\n            // unseen but heard",'''            if let Some(&wait) = with.get(&u) {
                self.hunt_stand(g, u, f.saturating_add((wait * FPS) as i32));
                continue;
            }
            self.army.hunt_goes.remove(&u);
''')
sub(A,'''            self.army.hunt_guard.retain(|u, _| hunters.contains(u));
''','''            self.army.hunt_guard.retain(|u, _| hunters.contains(u));
            self.army.hunt_goes.retain(|u, _| hunters.contains(u));
''')
cut(A,"    /// A hunter guards `b`: on a meeting","    fn hunt_wait(",'''    /// A hunter near a raider met in a fight stands where it is until frame `t`, when the last of its hunt is as near (`go_in_together`).
    /// One waiting beside a building of ours (`hunt_wait`) stands already
    fn hunt_stand(&mut self, g: &mut Game, u: i32, t: i32) {
        let stands = self.army.hunt_goes.insert(u, t).is_some() || self.army.hunt_guard.contains_key(&u);
        if let Some(at) = self.world.own.get(&u).map(|o| o.pos).filter(|_| !stands && (g.order_on_way(u) || g.unit_order_count(u) > 0)) {
            if !self.army_move(g, u, at, "hunt") {
                self.army.hunt_goes.remove(&u);
            }
        }
    }

    /// Our hunters whose time to go in has come are sent at their raider, at each world read: between two hunt rounds, as the round weighs
    /// every hunt anew and the last one's walk doesn't wait for it
    pub(super) fn hunters_go_in(&mut self, g: &mut Game) {
        let due: Vec<i32> = self.army.hunt_goes.iter().filter(|x| *x.1 <= g.frame).map(|x| *x.0).collect();
        for u in due {
            self.army.hunt_goes.remove(&u);
            let Some(&e) = self.army.hunt.get(&u).filter(|_| self.commander(u) == "hunt") else { continue };
            self.chase_unit(g, u, e, "hunt");
        }
    }

    /// A hunter guards `b`, the building of ours the raider is due at on a meeting, one order while it waits there.
    /// It keeps the 10 s hold of any order, and one already guarding `b` is not told again
''')
sub(A,'''        // (an ally's hunter stands where its player told: `ally_on`)
        let ally = || self.army.ally_on.iter().find(|x| x.1.id == b).map(|x| x.2);
        let Some(at) = self.world.own.get(&b).map(|o| o.pos).or_else(ally) else { return false };
''','''        let Some(at) = self.world.own.get(&b).map(|o| o.pos) else { return false };
''')
sub(A,'''            .filter(|&&u| self.army.members.contains(&u) && !g.order_on_way(u) && g.unit_order_count(u) == 0)
            .map(|&u| (u, self.commander(u)))
''','''            // (a hunter that stands till its hunt goes in has its answer: `hunt_goes`)
            .filter(|&&u| !self.army.hunt_goes.contains_key(&u))
            .filter(|&&u| self.army.members.contains(&u) && !g.order_on_way(u) && g.unit_order_count(u) == 0)
            .map(|&u| (u, self.commander(u)))
''')
cut(A,"/// A hunter of a raider met in a fight, as `waits_for` reads it","/// The hunters of the hunts weighed again",'''/// A hunter of a raider met in a fight, as `go_in_together` reads it: the seconds `left` to its own range of the raider, the
/// `secs` until their fire reaches it, and whether it is `held` by an order too young to be changed
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunter {
    pub id: i32,
    pub left: f32,
    pub secs: f32,
    pub held: bool,
}

/// The numbers of a hunter's row as our AIs tell it to each other (`Hunter::row`)
pub const ON_ROW: usize = 5;

impl Hunter {
    /// This hunter of raider `e`, as numbers
    pub fn row(&self, e: i32) -> [f64; ON_ROW] {
        [e as f64, self.id as f64, self.left as f64, self.secs as f64, self.held as i32 as f64]
    }

    /// See `row`: the raider and the hunter
    pub fn of_row(r: &[f64; ON_ROW]) -> (i32, Hunter) {
        (r[0] as i32, Hunter { id: r[1] as i32, left: r[2] as f32, secs: r[3] as f32, held: r[4] > 0.0 })
    }
}

/// How long each hunter of one raider stands so that they go in as the one force their odds count: until the last, the one with the longest
/// walk whoever's it is, is as near its range as they are. Each of our AIs asks it of the same hunters and orders its own
/// - The last is one free to walk: one held by a young order goes nowhere, and half the waits of v1a139 T1 were for such a one
/// - Only those their fire reaches within `stand`, the seconds an order holds, wait: one farther off can be told again before it is shot
///   at, so it walks on. One less than a `look` ahead goes at once
/// - They guarded the last one, which took them back to it and in behind it: a tail (owner, 2027-01-01: "useless")
fn go_in_together(us: &[Hunter], stand: f32, look: f32) -> BTreeMap<i32, f32> {
    let Some(last) = us.iter().max_by(|a, b| b.held.cmp(&a.held).then(a.left.total_cmp(&b.left)).then(b.id.cmp(&a.id))) else {
        return BTreeMap::new();
    };
    us.iter().filter(|x| x.left > 0.0 && x.secs <= stand && last.left - x.left > look).map(|x| (x.id, last.left - x.left)).collect()
}

''')
cut(A,"    /// A hunter for `waits_for`\n","    /// v1a131: a raider was told to deny",'''    /// A hunter for `go_in_together`
    fn hunter(id: i32, left: f32, secs: f32, held: bool) -> Hunter {
        Hunter { id, left, secs, held }
    }

    /// v1a234, v1a232, v1a231: 37-39% of a hunt joined with allies were there at the first contact, each player's hunters
    /// waiting for the last of their own only. Ours (1, 2) wait for the ally's (9), the farthest, each as long as it is ahead of it.
    /// The opposites: our own last waits for nobody nearer, and with no ally ours wait for our own last
    #[test]
    fn hunters_wait_for_the_last_whoever_owns_it() {
        let ours = [hunter(1, 4.0, 1.0, false), hunter(2, 9.0, 6.0, false)];
        let row = Hunter::of_row(&hunter(9, 20.0, 17.0, false).row(55));
        assert_eq!(row, (55, hunter(9, 20.0, 17.0, false)));
        let all: Vec<Hunter> = ours.into_iter().chain([row.1]).collect();
        assert_eq!(go_in_together(&all, 10.0, 2.0), [(1, 16.0), (2, 11.0)].into());
        assert_eq!(go_in_together(&ours, 10.0, 2.0), [(1, 5.0)].into());
        let near = [ours[0], ours[1], hunter(9, 5.0, 2.0, false)];
        assert_eq!(go_in_together(&near, 10.0, 2.0), [(1, 5.0), (9, 4.0)].into());
        // less than a look ahead is not worth two orders
        assert!(go_in_together(&[hunter(1, 8.0, 5.0, false), ours[1]], 10.0, 2.0).is_empty());
    }

    /// v1a139 T1 f=49747-50385: hunters 18 s from their raider turned back round their own tail while two allies' bases fell. That
    /// far off they walk on
    #[test]
    fn hunters_far_from_the_foe_walk_on() {
        let us = [hunter(1, 18.0, 15.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, false)];
        assert!(go_in_together(&us, 10.0, 2.0).is_empty());
    }

    /// v1a139 T1: half the waits were for a hunter itself held, so neither walked
    #[test]
    fn no_hunter_waits_for_one_that_is_held() {
        let us = [hunter(1, 8.0, 5.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, true)];
        assert_eq!(go_in_together(&us, 10.0, 2.0), [(1, 12.0)].into());
    }

    /// The opposite, sims ht0 f=17197-18150 and seed_od21_1 f=33120-36540: hunters that went in as each came died one by
    /// one. Near the foe they still wait for the last, and one in reach already fights
    #[test]
    fn hunters_near_the_foe_go_in_together() {
        let us = [hunter(1, 0.0, -3.0, false), hunter(2, 5.0, 2.0, false), hunter(3, 9.0, 6.0, false), hunter(4, 25.0, 22.0, false)];
        assert_eq!(go_in_together(&us, 10.0, 2.0), [(2, 20.0), (3, 16.0)].into());
    }

''')
src[A]=src[A].replace('(`waits_for`)','(`go_in_together`)')
sub(T,'        self.goal_allies(g);\n','        self.goal_allies(g);\n        self.hunters_go_in(g);\n')
sub(T,'pub(super) fn read_calls(&mut self, g: &Game)','pub(super) fn read_calls(&mut self, g: &mut Game)')
cut(M,"        // with none left, a second attack inside 10 s is a guard","        let Some(at) = self.world.enemies.get(&e).map(|x| x.pos) else { return false };\n        // the army's place",'''        // (with none left too: its guns fire at what comes near while it stands. It was told to guard a mate instead, and followed it
        // about, `v1a268`: a follower had a foe in range at 18 % of the looks with one near, an attacker at 33 %)
''')
sub(M,"        if busy && self.order_stands(g, u) {\n            self.ctr.move_held += 1;\n            return false;\n        }\n        // (with none left","        if self.order_stands(g, u) {\n            self.ctr.move_held += 1;\n            return false;\n        }\n        // (with none left")
cut(M,"    /// A fighter with no order left, its last attack younger than 10 s, guards","    /// Every aim goes out here",'')
sub(M,'''            // - but one such attack in 10 s (`beside_mate`)
            if self.beside_mate(g, u, from) {
''','''            // - but only while its minute has room for it: a foe that falls at once leaves it free again, and an attack a kill was four
            // orders in 285 frames to a Banshee #4654 (sim idle40 f=24405-24690). Its guns pick their own targets till then
            if self.order_stands(g, u) {
''')
for p,s in src.items(): open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if crlf[p] else s)
print('ok')
