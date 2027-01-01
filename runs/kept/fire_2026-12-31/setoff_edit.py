# Edit: no one guards another on a party's march; who is sooner there sets off later (raid_goes replaces raid_pace and raid_wait)
import re
def rd(p): return open(p,encoding='utf-8',errors='surrogateescape',newline='').read()
A='core-rs/src/brain/army.rs';T='core-rs/src/brain/team.rs';M='core-rs/src/brain/mod.rs'
src={p:rd(p) for p in (A,T,M)}; crlf={p:'\r\n' in s for p,s in src.items()}
src={p:s.replace('\r\n','\n') for p,s in src.items()}
def sub(p,a,b):
    assert src[p].count(a)==1,(p,src[p].count(a),a[:90]); src[p]=src[p].replace(a,b)
def cut(p,a,z,b):  # from a up to z (kept)
    s=src[p]; assert s.count(a)==1,(s.count(a),a[:80]); i=s.index(a); j=s.index(z,i); src[p]=s[:i]+b+s[j:]
sub(A,'''    /// the members that were at the leg first and guard one still on its way (`raid_gather`)
    pub raid_wait: BTreeSet<i32>,
''','''    /// the members, an ally's too, yet to set off for the leg, and the frame each does: the sooner one is there the later it leaves,
    /// so all come at once and none follows another (`sets_off`)
    pub raid_goes: BTreeMap<i32, i32>,
''')
sub(A,'''    /// the party's slowest, ours or an ally's, between its stops: it walks and the rest guard it (`raid_walk`)
    pub raid_pace: Option<i32>,
''','''    /// the seconds the party was last given to be at its leg: those late are given more only while they come on (`still_comes`)
    pub raid_span: f32,
''')
sub(A,'''    /// ...and whom of its party each called to a goal guards on the way (`raid_pace`)
    pub paced: BTreeMap<i32, i32>,
''','''    /// ...and those called to a goal that are to stand yet, as they would be there before the rest (`raid_goes`)
    pub held: BTreeSet<i32>,
''')
sub(A,'''is over (-1 for a hunt with no meeting), and whom it guards on its way
    /// there (-1 for nobody)''','''is over (-1 for a hunt with no meeting), and the frame it sets off
    /// (-1 for at once)''')
sub(A,'p.raid_line.get(&u).map_or(to, |x| to.add(x)), until)), p.raid_pace))','p.raid_line.get(&u).map_or(to, |x| to.add(x)), until)), p.raid_goes.get(&u).copied()))')
cut(A,'''        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.def, o.pos));
        let walks = ours''','''        self.army.raid_leg = leg;
''','')
sub(A,'''        self.army.raid_until = f.saturating_add((secs * FPS) as i32);
        self.army.raid_met = false;
        self.army.raid_pace = self.pace_setter();
    }

''','''        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
        let walks: Vec<(i32, f32)> = ours
            .chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)))
            .filter_map(|(u, def, at)| Some((u, self.walk_own(self.def(def)?, at, self.line_place(u, to), 0.0))))
            .collect();
        let secs = longest_walk(walks.iter().map(|w| w.1));
        // at the building itself nobody is held back: there the line goes in as it stands
        self.army.raid_goes = if leg.is_some() { sets_off(f, &walks) } else { BTreeMap::new() };
        self.army.raid_span = secs;
        self.army.raid_until = f.saturating_add((secs * FPS) as i32);
        self.army.raid_met = false;
    }

''')
cut(A,"    /// Who sets the party's pace between two stops (`pace_of`)","    #[track_caller]\n    fn raid_walk",'''    /// Sends a party's member on its way to the stop `p`, to its own place where the party has a line there. Each walks by itself and
    /// sets off so that all come at once (`raid_goes`). They guarded the slowest to take its speed, which made them a tail behind it that
    /// had a foe in gun range at 18-31 % of the looks with one near, against 29-39 % on a move (v1a265-268; owner: "of course they
    /// fight the least because they are just a tail behind other units, useless")
''')
cut(A,'''g: &mut Game, u: i32, p: Vec3, pace: Option<i32>) -> bool {''','''    /// Who joins a `party` about''','''g: &mut Game, u: i32, p: Vec3) -> bool {
        let own = self.world.own.get(&u).and_then(|o| Some((o.pos, self.def(o.def)?.range_ground)));
        let lined = self.army.raid_line.contains_key(&u);
        let p = self.line_place(u, p);
        self.army_move(g, u, own.filter(|_| !lined).map_or(p, |(at, reach)| stands_off(at, p, reach)), "raid")
    }

''')
sub(A,'''        self.army.raid_wait.clear();
        self.army.raid_musters = true;
        self.raid_leg_to(f, Some(at));
''','''        self.army.raid_musters = true;
        self.raid_leg_to(f, Some(at));
        // (the party stops where it is and the joiners come up behind it: nobody is held back)
        self.army.raid_goes.clear();
''')
sub(A,'''        self.army.raid_allies.iter().all(|(&u, &(def, at))| {
            self.def(def).is_none_or(|d| at.d2(&self.line_place(u, leg)) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)
        })
    }
''','''        self.army.raid_allies.iter().all(|(&u, &(def, at))| self.at_leg(u, def, at, leg))
    }

    /// Whether the party's member `u` of kind `def`, standing at `at`, is at the stop `leg`: its guns cover its place there by the next look
    fn at_leg(&self, u: i32, def: i32, at: Vec3, leg: Vec3) -> bool {
        self.def(def).is_none_or(|d| at.d2(&self.line_place(u, leg)) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)
    }
''')
cut(A,"        // the one that set the pace is dead or gone: the next slowest does\n","        // (with no ally called, only the time",'''        // whose time to set off has come is sent (`raid_gather`), an ally's by the call that holds it no longer (`calls`)
        let held = self.army.raid_goes.len();
        self.army.raid_goes.retain(|_, t| *t > g.frame);
        if self.army.raid_goes.len() < held {
            self.due.push(super::Due::Gather);
        }
''')
sub(A,'''            } else if !self.raid_told(u, p) || still && o.pos.d2(&p) > d.range_ground.max(d.radius) {
                let pace = self.army.paced.get(&u).copied();
                self.raid_walk(g, u, p, pace);
''','''            } else if !self.army.held.contains(&u) && (!self.raid_told(u, p) || still && o.pos.d2(&p) > d.range_ground.max(d.radius)) {
                self.raid_walk(g, u, p);
''')
cut(A,"        // the members with no order, and those still on their way: not idle and not guarding","        // (none is waited for past the time",'''        // the members with no order, and those still on their way. One on a guard (a hunter's, of a building) comes to no leg by it: it
        // is told its leg as an idle one is. Waited for as the last one walking, the Fatboy #15044, set to guard a Tidal Generator,
        // held the party of 21 for a minute (v1a266 T2 26:09)
        let (free, mut walking): (Vec<i32>, Vec<i32>) = party.iter().copied().partition(|&u| idle(u) || g.guard_sent_last(u));
''')
cut(A,"        let at_leg = |u: i32| {\n            self.world.own.get(&u).is_some_and(|o| {","        let (late, there)",'''        let at_leg = |u: i32| self.world.own.get(&u).is_some_and(|o| self.at_leg(u, o.def, o.pos, leg));
''')
cut(A,"        let pace = self.army.raid_pace.filter(|s| self.world.own.contains_key(s) ||","        // (with none of ours left, the allies' go on",'''        for u in late {
            // (one whose time hasn't come stands where it is, and is waited for)
            if self.army.raid_goes.contains_key(&u) || self.raid_walk(g, u, leg) {
                walking.push(u);
            }
        }
        // those there first stand till the last one comes
        if waits && !walking.is_empty() {
            return;
        }
        // the time is over and some are still on their way, as all are to come at its end: given what they still need, as long as they come on
        if !waits {
            let ours = walking.iter().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
            let all = ours.chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)));
            let rest = all
                .filter(|&(u, k, p)| !self.at_leg(u, k, p, leg))
                .filter_map(|(u, k, p)| Some(self.walk_own(self.def(k)?, p, self.line_place(u, leg), 0.0)))
                .filter(|&s| still_comes(s, self.army.raid_span));
            let rest = longest_walk(rest);
            if rest > 0.0 {
                self.army.raid_span = rest;
                self.army.raid_until = g.frame.saturating_add((rest * FPS) as i32);
                self.army.raid_met = false;
                return;
            }
        }
''')
sub(A,'''"[ANV-GATHER] f={} n={} at ({:.0},{:.0}) -> {} legs left={} line={} wide={:.0}",''','''"[ANV-GATHER] f={} n={} at ({:.0},{:.0}) -> {} legs left={} line={} wide={:.0} held={} for={:.0}",''')
sub(A,'''            2.0 * self.army.raid_line.values().map(|x| x.d2(&Vec3::default())).fold(0.0, f32::max)
        ));
        if let Some(p) = next {
''','''            2.0 * self.army.raid_line.values().map(|x| x.d2(&Vec3::default())).fold(0.0, f32::max),
            self.army.raid_goes.len(),
            self.army.raid_goes.values().max().map_or(0.0, |t| (t - g.frame) as f32 / FPS)
        ));
        if let Some(p) = next {
''')
cut(A,"            let pace = self.army.raid_pace;\n            for u in sent_on(","    /// A party ended: what it was weighed",'''            for u in there {
                if !self.army.raid_goes.contains_key(&u) {
                    self.raid_walk(g, u, p);
                }
            }
        }
    }

''')
sub(A,'''                        self.army.raid_allies.remove(u);
                        self.army.raid_wait.remove(u);
''','''                        self.army.raid_allies.remove(u);
                        self.army.raid_goes.remove(u);
''')
sub(A,'''is_some_and(|l| !self.army.raid_wait.contains(&u) && !self.raid_told(u, l)) => {''','''is_some_and(|l| !self.army.raid_goes.contains_key(&u) && !self.raid_told(u, l)) => {''')
cut(A,"                                    let pace = self.army.raid_pace;\n","                                }\n                            }\n                            _ if self.army.raid_leg.is_none()","                                    self.raid_walk(g, u, l);\n")
sub(A,'''                let first = legs.pop_front();
                self.army.raid_wait.clear();
''','''                let first = legs.pop_front();
''')
sub(A,'''first.filter(|_| self.commander(u) == "raid") {''','''first.filter(|_| !self.army.raid_goes.contains_key(&u) && self.commander(u) == "raid") {''')
cut(A,"/// Who of ours is sent on from a stop:","/// Each kind of ours' part of a kill",'''/// When each of a party sets off at frame `f`, by its walk in seconds to its place at the next stop: so that it comes there with the last
/// one. The last itself, and one with no way there, leave at once and aren't in it. Each at its own speed from the same moment, v1a228's
/// parties of 46 to 168 a second came strung out and had 0.2 of the metal that stood against them, told 1.7 to 1
fn sets_off(f: i32, walks: &[(i32, f32)]) -> BTreeMap<i32, i32> {
    let last = longest_walk(walks.iter().map(|w| w.1));
    walks.iter().map(|w| (w.0, f.saturating_add(((last - w.1) * FPS) as i32))).filter(|w| w.1 > f).collect()
}

/// Whether one with `rest` seconds still to walk, the `span` it was given over, is waited for that much longer: it has come at least half
/// its way. One held up is not (a stuck Tick held T3's 22 fighters for 27 minutes, v1a210), and as each wait is at most half of the one
/// before, they are never over twice the first
fn still_comes(rest: f32, span: f32) -> bool {
    rest <= span / 2.0
}

''')
cut(A,"/// Who sets a party's pace: its slowest","/// What a goal pays a second",'')
cut(A,"    /// The pace setter still shooting at the stop","    /// A Thug of 1,000 health",'''    /// One held up is waited for no longer than twice its time. The opposite: one a little late is, so the party doesn't go on in pieces
    #[test]
    fn the_late_are_waited_for_while_they_come() {
        assert!(still_comes(3.0, 40.0) && still_comes(20.0, 40.0));
        assert!(!still_comes(39.0, 40.0) && !still_comes(21.0, 40.0));
    }

''')
cut(A,"    /// v1a228's parties mixed speeds from 46","    /// v1a199's four armies together",'''    /// v1a228's parties mixed speeds from 46 to 168 and died strung out: over 1,680 the fast one leaves 26.5 s after the slow one and both
    /// come at 36.5 s. The opposites: the slowest leaves at once, one with no way there holds nobody back, equals all leave together
    #[test]
    fn all_of_a_party_come_at_once() {
        let way = |v: f32| 1680.0 / v;
        let goes = sets_off(900, &[(7, way(168.0)), (70, way(46.0)), (8, f32::MAX)]);
        assert!(!goes.contains_key(&70) && !goes.contains_key(&8));
        let comes = goes[&7] as f32 / FPS + way(168.0);
        assert!((comes - (30.0 + way(46.0))).abs() < 0.1, "{comes}");
        assert!(sets_off(900, &[(7, 20.0), (8, 20.0)]).is_empty());
        // an ally's unit is told when it sets off, and nothing once it may
        let mut army = Army::default();
        army.raid.insert(7, Vec3::default());
        army.raid_prey = Some(0);
        army.raid_allies.insert(70, (5, Vec3::default()));
        assert_eq!(army.calls()[5], -1.0);
        army.raid_goes.insert(70, 1200);
        assert_eq!(army.calls()[5], 1200.0);
    }

''')
sub(T,'        let mut paced = std::collections::BTreeMap::new();\n','        let mut held = std::collections::BTreeSet::new();\n')
sub(T,'paced.insert(r[0] as i32, r[5] as i32);','held.insert(r[0] as i32);')
sub(T,'|| paced != self.army.paced;','|| held != self.army.held;')
sub(T,'        self.army.paced = paced;\n','        self.army.held = held;\n')
sub(M,'''        self.army.goals_mut().for_each(|p| {
            p.raid_wait.remove(&u);
        });
''','')
for p,s in src.items(): open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if crlf[p] else s)
print('ok',crlf)
