exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
A='core-rs/src/brain/army.rs'; T='core-rs/src/brain/team.rs'; M='core-rs/src/brain/mod.rs'; E='core-rs/src/brain/econ.rs'
t=open(A,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
i=t.index("    /// What a kind of ours has done in this game against what our fighters did together"); j=t.index("    /// How many of itself a raider of this kind counts as against a post")
t=t[:i]+'''    /// What a kind of ours has done in this game against what they field now, over what our fighters did together, by all of our
    /// side's players (`team::trades`, `trade_rel`): the lab's price for the kind is weighed by it (`fighters_gain`), and a new
    /// lab's units too. By pairing: a Pawn's kills of Grunts say nothing of it against a Sumo (v1a34). Each player's own pairings,
    /// set against a forecast of each, held a few units a cell and read 0.92-1.0 for nearly every kind with hundreds of them
    /// dead: `corthud ... did=0.94`, 353 lost for 0.52 killed a metal (v1a260). At 20-35 minutes of v1a254-260 the price ranked our
    /// kinds as they traded in the ten minutes after at 0.41, the price times this record at 0.56 (`what_foretells.py`). Tier 1
    /// was 41-64 % of the fighters made at 25:00-30:00 (owner: "tbh you build kinda too many t1 and not enough t2 units")
    /// - over the kinds its guns can hit alone: an anti-air bot is there for their aircraft, and set against all that walks it
    /// would read as next to nothing and no more be made
    pub fn did_rel(&self, d: &Def) -> f32 {
        // a bomber's record is its runs', already in what the next run costs (`BombBook`): weighed here too it would count
        // every loss twice
        if self.is_bomber(d) {
            return 1.0;
        }
        let ev = self.defs.e_per_m;
        let hits = |t: i32| self.def(t).is_none_or(|t| self.defs.dps(d, t) > 0.0);
        let (own, all) = super::team::trades(self.ally, d.id);
        let own: Vec<_> = own.into_iter().filter(|x| hits(x.0)).collect();
        // their fighters, and their armed buildings we know, which it meets too: Pawns were made at 30:00 with 19 of them dead
        // to Light Laser Towers since 20:00 and nothing weighed for it (sim gate 2026-12-15)
        let towers = self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|t| !t.mobile && t.is_armed())).map(|e| (e.def, 1.0));
        let mix = self.enemy_mix().into_iter().chain(towers).filter(|x| hits(x.0));
        let field: Vec<(i32, f32)> = mix.filter_map(|(t, k)| Some((t, k * self.def(t)?.value(ev)))).collect();
        trade_rel(&own, all, d.value(ev), &field)
    }

'''.replace('\n',nl)+t[j:]
i=t.index("/// What a kind destroyed for each metal it lost (`own`: destroyed, lost)"); j=t.index("/// Who sets a party's pace:")
t=t[:i]+'''/// What a kind destroyed for each metal it lost against what they `field` (their kind, metal), over what all our fighters did together
/// (`all`: destroyed, lost). `own` is its record with each of their kinds. One unit of it (`one`) is taken as known: in all at the
/// army's rate, in each pairing at what the kind did in all. So a kind not fielded yet reads 1, one unit's outcome moves it by half,
/// and hundreds make it what they did. The pairings count by the metal they field of each, in log, where twice and half cancel
fn trade_rel(own: &[(i32, f32, f32)], all: (f32, f32), one: f32, field: &[(i32, f32)]) -> f32 {
    let one = one.max(f32::EPSILON);
    let rate = |took: f32, lost: f32, known: f32| (took + known * one) / (lost + one);
    let army = rate(all.0, all.1, 1.0);
    let sum = own.iter().fold((0.0, 0.0), |s, x| (s.0 + x.1, s.1 + x.2));
    let kind = rate(sum.0, sum.1, army);
    let (mut ln, mut w) = (0.0f32, 0.0f32);
    for &(t, m) in field {
        let (took, lost) = own.iter().find(|x| x.0 == t).map_or((0.0, 0.0), |x| (x.1, x.2));
        ln += m * (rate(took, lost, kind) / army).max(f32::EPSILON).ln();
        w += m;
    }
    if w > 0.0 { (ln / w).exp() } else { kind / army }
}

'''.replace('\n',nl)+t[j:]
i=t.index("#[cfg(test)]"+nl+"mod trade_tests {")
t=t[:i]+'''#[cfg(test)]
mod trade_tests {
    use super::*;

    /// The Thugs of v1a260 (54,151 metal lost, 28,313 killed) and Pyros (28,900, 24,900) against an army at 0.57: the Pyro is worth
    /// more of its forecast than the Thug, where both read about 1. The opposite: a kind that never fought is taken at the army's
    /// rate however badly that army does, one unit's loss moves it by half and no more, and a kill lifts it
    #[test]
    fn a_kind_is_weighed_by_what_it_did_beside_the_rest() {
        let all = (153_510.0, 269_867.0);
        let field = [(1, 1000.0)];
        let (thug, pyro) = (trade_rel(&[(1, 28_313.0, 54_151.0)], all, 180.0, &field), trade_rel(&[(1, 24_900.0, 28_900.0)], all, 296.0, &field));
        assert!(thug < 0.95 && pyro > 1.45, "{thug} {pyro}");
        assert!((trade_rel(&[], all, 180.0, &field) - 1.0).abs() < 1e-3);
        assert!((trade_rel(&[(-1, 0.0, 180.0)], all, 180.0, &field) - 0.5).abs() < 1e-3);
        assert!(trade_rel(&[(1, 180.0, 0.0)], all, 180.0, &field) > 1.5);
        assert!((trade_rel(&[], (0.0, 0.0), 180.0, &[]) - 1.0).abs() < 1e-3);
    }

    /// By pairing: a kind that beats their Grunts (1) and dies to their Mammoths (2) is worth less once Mammoths are what they field,
    /// and with a kind it never met (3) it is taken at what it did in all
    #[test]
    fn a_record_counts_against_what_they_field() {
        let own = [(1, 6000.0, 2000.0), (2, 500.0, 5000.0)];
        let at = |field: &[(i32, f32)]| trade_rel(&own, (10_000.0, 10_000.0), 50.0, field);
        assert!(at(&[(1, 900.0), (2, 100.0)]) > 1.5 && at(&[(1, 100.0), (2, 900.0)]) < 0.3);
        assert!((at(&[(3, 500.0)]) - 6500.0 / 7000.0).abs() < 0.02);
    }

    /// Four players' Thugs are one record: what one player's lost another's price knows of, and the other side's is its own
    #[test]
    fn the_sides_players_keep_one_record() {
        super::super::team::traded(71, 5, 1, 100.0, 400.0);
        super::super::team::traded(71, 5, 1, 50.0, 200.0);
        super::super::team::traded(71, 6, 2, 300.0, 100.0);
        super::super::team::traded(72, 5, 1, 900.0, 0.0);
        assert_eq!(super::super::team::trades(71, 5), (vec![(1, 150.0, 600.0)], (450.0, 700.0)));
        assert_eq!(super::super::team::trades(73, 5), (vec![], (0.0, 0.0)));
    }
}
'''.replace('\n',nl)
open(A,'w',encoding='utf8',newline='').write(t)
ed(T,[("what each kind of fighter of a side destroyed and lost, all its players' together (`traded`): (ally, kind), (destroyed, lost)","what each kind of fighter of a side did with each kind of theirs, all its players' together (`traded`): (ally, ours, theirs or -1\n    /// for a killer never seen), (destroyed, lost)"),
("BTreeMap<(i32, i32), (f32, f32)>>","BTreeMap<(i32, i32, i32), (f32, f32)>>"),
("/// Books what a fighter of `kind` destroyed or that one of it was lost, for all players of the side\npub fn traded(ally: i32, kind: i32, took: f32, lost: f32) {","/// Books what a fighter of `kind` destroyed of `theirs`, or lost to it, for all players of the side\npub fn traded(ally: i32, kind: i32, theirs: i32, took: f32, lost: f32) {"),
("t.entry((ally, kind)).or_default()","t.entry((ally, kind, theirs)).or_default()"),
("/// What the side's fighters of `kind` destroyed and lost so far, and what all its fighters did (`traded`)\npub fn trades(ally: i32, kind: i32) -> ((f32, f32), (f32, f32)) {","/// What the side's fighters of `kind` did with each of their kinds so far (theirs, destroyed, lost), and what all its fighters did\npub fn trades(ally: i32, kind: i32) -> (Vec<(i32, f32, f32)>, (f32, f32)) {"),
("t.range((ally, i32::MIN)..=(ally, i32::MAX))","t.range((ally, i32::MIN, i32::MIN)..=(ally, i32::MAX, i32::MAX))"),
("        (t.get(&(ally, kind)).copied().unwrap_or_default(), all)","        (t.range((ally, kind, i32::MIN)..=(ally, kind, i32::MAX)).map(|x| (x.0 .2, x.1 .0, x.1 .1)).collect(), all)")])
ed(M,[("        // (whoever killed it: a shell from past our sight has no name, and the kinds that die to those were never booked)\n        if let Some(o)","        // (whoever killed it: a shell from past our sight has no name, and the kinds that die to those were never booked)\n        let by = self.world.enemies.get(&attacker).map_or(-1, |e| e.def);\n        if let Some(o)"),
("team::traded(self.ally, d.id, 0.0,","team::traded(self.ally, d.id, by, 0.0,"),("team::traded(self.ally, k, m * part, 0.0)","team::traded(self.ally, k, vd, m * part, 0.0)"),
("/// into `did` when it dies","/// into our side's record (`team::traded`) when it dies"),("counted against the killer's kind (`did`)","counted against the killer's kind (`team::traded`)"),("its kind's metal lost (`did`)","its kind's metal lost (`team::traded`)"),
("the damage as metal counted for our kind against theirs (`did`)","the damage kept for our kind's part of the kill (`landed`)"),("the damage each landed on it (`did`)","the damage each landed on it (`team::traded`)")])
ed('core-rs/src/world.rs',[("(`Brain::did`)","(`team::traded`)")])
ed(A,[("as the record weighs a kind's fights (`did_parts`)","as the record weighs a kind's fights (`trade_rel`)")])
t=open(E,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
i=t.index("                    // the record with what it is made of"); j=t.index("                    format!(",i)
t=t[:i]+'''                    // the record with what it is made of: the kind's three largest pairings, `theirs:destroyed/lost`, and all our
                    // fighters' (`team::trades`)
                    let (mut own, all) = super::team::trades(self.ally, d.id);
                    own.sort_by(|a, b| (b.1 + b.2).total_cmp(&(a.1 + a.2)));
                    let by: String = own.iter().take(3).map(|x| format!("{}:{:.0}/{:.0} ", self.def(x.0).map_or("?", |t| t.name.as_str()), x.1, x.2)).collect();
                    let by = format!("{by}of {:.0}/{:.0}", all.0, all.1);
'''.replace('\n',nl)+t[j:]
open(E,'w',encoding='utf8',newline='').write(t)
