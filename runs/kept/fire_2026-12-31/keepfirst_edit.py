# after bodyfirst_edit.py: the held place keeps enough to beat their strongest group before anyone hunts
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""        let mut free: Vec<(i32, Vec3, &Def)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u))
""","""        let stay = self.place_keeps();
        let mut free: Vec<(i32, Vec3, &Def)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u) && !stay.contains(u))
"""),
("""    /// Whether a foe at `at` is one for the body that holds""","""    /// The fighters the place our body holds keeps before any may hunt: the nearest to it, as many as beat, with the allies there, the
    /// strongest group of theirs we know of, and all while that takes more than are free. Nobody while we hold none. Hunts took theirs
    /// first: 7 to 14 of each guard's fighters were out on them, and under 30% stood at the place at most looks (practice game es_od_1)
    fn place_keeps(&self) -> BTreeSet<i32> {
        let Some(at) = self.army.hold_at else {
            return BTreeSet::new();
        };
        let foes = self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|d| d.is_armed() && d.mobile && !d.flies && !d.commander));
        let group = strongest_group(foes.map(|e| (e.pos, e.def, self.def(e.def).map_or(0.0, |d| d.value(self.defs.e_per_m)))), 2.0 * self.army.line_reach);
        let mut near: Vec<(i32, Vec3, i32)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u))
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.id, o.pos, o.def))
            .collect();
        // along: who stands there or comes from our side of it, over ground the body walks anyway
        near.sort_by(|a, b| a.1.d2(&at).total_cmp(&b.1.d2(&at)).then(a.0.cmp(&b.0)));
        let allies = self.allies_by(at, 0.0);
        let ours = |n: usize| -> Vec<(i32, f32)> { allies.iter().copied().chain(near[..n].iter().map(|u| (u.2, 1.0))).collect() };
        let theirs = self.force_of(&group, &ours(near.len())).strength();
        // the fewest that win, found by halving: one more of ours never makes us weaker
        let (mut few, mut enough) = (0, near.len());
        while few < enough {
            let mid = (few + enough) / 2;
            if self.force_of(&ours(mid), &group).strength() > theirs {
                enough = mid;
            } else {
                few = mid + 1;
            }
        }
        near[..enough].iter().map(|u| u.0).collect()
    }

    /// Whether a foe at `at` is one for the body that holds"""),
("""/// The nearest place to `from` on the way to `home` that `holds`""","""/// The kinds (each with how many) of the strongest group among `foes` (place, kind, worth): those in one square of `side`, the one worth most.
/// By squares, so each foe is looked at once: a group that stands across two is read as its larger part
fn strongest_group(foes: impl Iterator<Item = (Vec3, i32, f32)>, side: f32) -> Vec<(i32, f32)> {
    let mut squares: BTreeMap<(i32, i32), (f32, BTreeMap<i32, f32>)> = BTreeMap::new();
    for (p, kind, worth) in foes {
        let s = squares.entry(((p.x / side.max(1.0)) as i32, (p.z / side.max(1.0)) as i32)).or_default();
        s.0 += worth;
        *s.1.entry(kind).or_default() += 1.0;
    }
    squares.into_values().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(Vec::new(), |s| s.1.into_iter().collect())
}

/// What a held place is kept for is their strongest group, not all of theirs wherever they stand, nor the most units
#[test]
fn the_strongest_group_is_the_one_worth_most() {
    let at = |x: f32| Vec3 { x, y: 0.0, z: 100.0 };
    let foes = [(at(100.0), 1, 50.0), (at(200.0), 1, 50.0), (at(300.0), 1, 50.0), (at(5100.0), 2, 400.0), (at(5200.0), 1, 50.0)];
    assert_eq!(strongest_group(foes.into_iter(), 1500.0), [(1, 1.0), (2, 1.0)]);
    assert!(strongest_group(std::iter::empty(), 1500.0).is_empty(), "nobody known: nobody is kept");
}

/// The nearest place to `from` on the way to `home` that `holds`""")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
