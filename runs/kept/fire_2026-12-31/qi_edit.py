# Edit: a helper arrives before it is weighed again; the energy a new constructor could build is counted against one gap; fire orders go through the chain
import re
def rd(p): return open(p,encoding='utf-8',errors='surrogateescape',newline='').read()
def go(p,subs):
    s=rd(p); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(s.count(a),a[:90])
    for a,b in subs: s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
E='core-rs/src/brain/econ.rs'; M='core-rs/src/brain/mod.rs'; A='core-rs/src/brain/army.rs'
go(E,[('''        let mut pre_eco = None;
        let waits = self
''','''        let mut pre_eco = None;
        // - once it is there: what it walks to help stands, so it arrives first (owner: "walking costs time (energy and metal)"). Weighed
        // on the way at any wreck, building, enemy or claim anywhere, 114 of 226 walking helpers turned round before they helped anybody
        // (the growing player in four practice games of `qh`, 12:00-20:00). What it helps gone, its order ends and it is free; a foe on
        // the way is its safety's to answer
        let on_way = self.world.own.get(&bid).is_some_and(|o| {
            let (Job::Assist(t) | Job::Repair(t)) = o.job else { return false };
            let (Some(q), Some(d)) = (self.world.own.get(&t), self.def(o.def)) else { return false };
            let Some(qd) = self.def(q.def) else { return false };
            arrives_first(qd.mobile, o.pos.d2(&q.pos), d.build_distance + (qd.xsize.max(qd.zsize) * 4) as f32)
        });
        if fresh && on_way && g.unit_order_count(bid) > 0 {
            if let Some(o) = self.world.own.get_mut(&bid) {
                o.job_frame = g.frame;
            }
            self.search_end(bid, "on its way to help");
            return;
        }
        let waits = self
'''),
('''/// What a builder on its way to a job worth `v`,''','''/// Whether a helper `away` from what it helps comes there before it is weighed again: it does while that is out of its reach and
/// stands. One that moves (a fighter to mend, a builder to help) may never be reached, so its helper looks again on the way
fn arrives_first(moves: bool, away: f32, reach: f32) -> bool {
    !moves && away > reach
}

/// What each energy building in `kinds` (its value with `had` energy a second of the gap already covered, its rate) is worth beside the
/// better ones: the best first, each next one over what those before it leave of the gap. All were counted over the whole gap, so an
/// Advanced Construction Bot read a Fusion, a Cloakable Fusion and an Advanced Fusion Reactor as three jobs that each fill it
fn one_gap(kinds: &[f32], worth: impl Fn(usize, f32) -> f32) -> Vec<(usize, f32)> {
    let (mut left, mut had, mut out): (Vec<usize>, f32, Vec<(usize, f32)>) = ((0..kinds.len()).collect(), 0.0, Vec::new());
    while let Some((i, v)) = left.iter().map(|&i| (i, worth(i, had))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) {
        if v <= 0.0 {
            break;
        }
        out.push((i, v));
        had += kinds[i];
        left.retain(|&x| x != i);
    }
    out
}

#[cfg(test)]
mod one_gap_tests {
    use super::*;

    /// A gap one reactor fills makes one job, not three; the opposite: a gap for all of them leaves all three
    #[test]
    fn a_gap_is_filled_once() {
        let rates = [750.0, 750.0, 3000.0];
        // worth a unit of gap covered, less a price
        let worth = |gap: f32| move |i: usize, had: f32| ((gap - had).clamp(0.0, rates[i]) - 500.0).max(-500.0);
        assert_eq!(one_gap(&rates, worth(800.0)).len(), 1);
        assert_eq!(one_gap(&rates, worth(4500.0)).len(), 3);
    }

    /// A helper comes to the standing building it set out for; at it, or after one that walks, it is weighed again
    #[test]
    fn a_helper_arrives_first() {
        assert!(arrives_first(false, 900.0, 180.0));
        assert!(!arrives_first(false, 150.0, 180.0) && !arrives_first(true, 900.0, 180.0));
    }
}

/// What a builder on its way to a job worth `v`,'''),
])
s=rd(E).replace('\r\n','\n')
i=s.index('''            jobs.push((v, rate, tt - build + tb, Some(opt), d.value(ev)));'''); j=s.rindex('        for &opt in &cv.options {\n            let Some(d) = self.def(opt) else { continue };',0,i)
print(s[j-700:i+150])
go(M,[('''        for (u, hold) in fire {
            g.fire_state(u''','''        for (u, hold) in fire {
            // (through the chain as any order: sent past it, the Ballista #14432 was ordered by no branch, v1a268 8:03)
            if !self.chain(g, u, "aim") {
                continue;
            }
            g.fire_state(u''')])
