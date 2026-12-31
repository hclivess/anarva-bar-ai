import re
exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
def cut(path,a,b,new):
    """Replaces from the line start of `a` up to (not with) `b`, line endings kept"""
    t=open(path,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
    assert t.count(a)==1,(a,t.count(a)); i=t.index(a); j=t.index(b,i)
    open(path,'w',encoding='utf8',newline='').write(t[:i]+new.replace('\n',nl)+t[j:])
A='core-rs/src/brain/army.rs'
cut(A,"    /// What a kind of ours has done against what they field now, in this game, over","    /// What `n` more of","    @@\n") if False else None
# the record of a kind: from its comment to the end of the square law's exchange
t=open(A,encoding='utf8',newline='').read()
i=t.index("    /// What a kind of ours has done against what they field now, in this game, over"); j=t.index("    /// How many of itself a raider of this kind counts as against a post")
nl='\r\n' if '\r\n' in t else '\n'
new='''    /// What a kind of ours has done in this game against what our fighters did together, over all of our side's players
    /// (`team::trades`, `trade_rel`): the lab's price for the kind is weighed by it (`fighters_gain`), and a new lab's units
    /// too. One record a kind: by player and by each kind of theirs, set against a forecast of each pairing, a cell held a
    /// few units and the record read 0.92-1.0 for nearly every kind with hundreds of them dead, `corthud ... did=0.94` with
    /// 353 lost for 0.52 killed a metal (v1a260). At 20-35 minutes of v1a254-260 the price ranked our kinds as they traded in
    /// the ten minutes after at 0.41, the price times this record at 0.56, higher in 14 of 19 (`what_foretells.py`). Tier 1
    /// was 41-64 % of the fighters made at 25:00-30:00 (owner: "tbh you build kinda too many t1 and not enough t2 units")
    pub fn did_rel(&self, d: &Def) -> f32 {
        // a bomber's record is its runs', already in what the next run costs (`BombBook`): weighed here too it would count
        // every loss twice
        if self.is_bomber(d) {
            return 1.0;
        }
        let (own, all) = super::team::trades(self.ally, d.id);
        trade_rel(own, all, d.value(self.defs.e_per_m))
    }

'''
t=t[:i]+new.replace('\n',nl)+t[j:]
open(A,'w',encoding='utf8',newline='').write(t)
ed(A,[("        let took = self.did.iter().filter(|x| self.def(x.0 .0).is_some_and(fights)).map(|x| x.1 .0).sum();\n",""),
("        (took, alive + self.army.fought_dead)","        (self.army.fought_took, alive + self.army.fought_dead)"),
("    pub fought_dead: f32,","    pub fought_dead: f32,\n    /// the worth of theirs our own fighters destroyed, each kill at the part of it they landed (`kill_shares`)\n    pub fought_took: f32,"),
("/// Who sets a party's pace:",'''/// What a kind destroyed for each metal it lost (`own`: destroyed, lost) over what all our fighters did together (`all`), one unit
/// of the kind (`one`) at the army's rate known before it has met anyone: a kind not fielded yet reads 1, one unit's outcome moves it
/// by half, and hundreds make it what they did. Set against an even trade instead, every kind of an army that loses reads under 1 and
/// it is answered with fewer fighters
fn trade_rel(own: (f32, f32), all: (f32, f32), one: f32) -> f32 {
    let one = one.max(f32::EPSILON);
    let rate = (all.0 + one) / (all.1 + one);
    (own.0 + rate * one) / ((own.1 + one) * rate)
}

/// Who sets a party's pace:''')])
M='core-rs/src/brain/mod.rs'
t=open(M,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
i=t.index("    /// what each of our kinds has done against each of theirs in this game, by (ours, theirs)"); j=t.index("    pub did: BTreeMap<(i32, i32), (f32, f32)>,"); j=t.index(nl,j)+len(nl); t=t[:i]+t[j:]
i=t.index("        if let Some(by) = self.world.enemies.get(&attacker).map(|e| e.def) {"+nl+"            let lost = self"); j=t.index("        self.eye_dead(g, u);",i)
t=t[:i]+'''        // (whoever killed it: a shell from past our sight has no name, and the kinds that die to those were never booked)
        if let Some(o) = self.world.own.get(&u).filter(|o| o.done) {
            if let Some(d) = self.def(o.def).filter(|d| army::fights(d)) {
                team::traded(self.ally, d.id, 0.0, d.value(self.defs.e_per_m));
            }
        }
'''.replace('\n',nl)+t[j:]
open(M,'w',encoding='utf8',newline='').write(t)
ed(M,[('''                    self.did.entry((k, vd)).or_default().0 += m * part;
                    // the record moved: the kind's weighing kept for the frame goes with it
                    self.did_cache.clear();
''','''                    if self.def(k).is_some_and(army::fights) {
                        team::traded(self.ally, k, m * part, 0.0);
                        self.army.fought_took += m * part;
                    }
'''),("            did: Default::default(),\n","")])
t=open(M,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
t=re.sub(r"[^\n]*did_cache: memo::Memo::new\([^\n]*\n","",t)
L=t.split('\n'); k=next(i for i,l in enumerate(L) if 'pub did_cache:' in l); s=k
while L[s-1].strip().startswith('///'): s-=1
print('cut with did_cache:',[x.strip()[:90] for x in L[s:k+1]]); del L[s:k+1]
open(M,'w',encoding='utf8',newline='').write('\n'.join(L))
ed('core-rs/src/brain/team.rs',[("    static FATES: std::cell::RefCell<Vec<(i32, Fates)>> = const { std::cell::RefCell::new(Vec::new()) };",'''    static FATES: std::cell::RefCell<Vec<(i32, Fates)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// what each kind of fighter of a side destroyed and lost, all its players' together (`traded`): (ally, kind), (destroyed, lost)
    static TRADES: std::cell::RefCell<std::collections::BTreeMap<(i32, i32), (f32, f32)>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };'''),
("    FATES.with(|f| f.borrow_mut().clear());","    FATES.with(|f| f.borrow_mut().clear());\n    TRADES.with(|t| t.borrow_mut().clear());"),
("/// Tells our allies which raiders we hunt now,",'''/// Books what a fighter of `kind` destroyed or that one of it was lost, for all players of the side
pub fn traded(ally: i32, kind: i32, took: f32, lost: f32) {
    TRADES.with(|t| {
        let mut t = t.borrow_mut();
        let r = t.entry((ally, kind)).or_default();
        *r = (r.0 + took, r.1 + lost);
    });
}

/// What the side's fighters of `kind` destroyed and lost so far, and what all its fighters did (`traded`)
pub fn trades(ally: i32, kind: i32) -> ((f32, f32), (f32, f32)) {
    TRADES.with(|t| {
        let t = t.borrow();
        let all = t.range((ally, i32::MIN)..=(ally, i32::MAX)).fold((0.0, 0.0), |s, x| (s.0 + x.1 .0, s.1 + x.1 .1));
        (t.get(&(ally, kind)).copied().unwrap_or_default(), all)
    })
}

/// Tells our allies which raiders we hunt now,''')])
E='core-rs/src/brain/econ.rs'
t=open(E,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
i=t.index("                    // the record with the three pairings that weigh most in it"); j=t.index("                    format!(",i)
t=t[:i]+'''                    // the record with what it is made of: the kind's destroyed/lost of all our fighters' (`team::trades`)
                    let (own, all) = team::trades(self.ally, d.id);
                    let by = format!("{:.0}/{:.0} of {:.0}/{:.0}", own.0, own.1, all.0, all.1);
'''.replace('\n',nl)+t[j:]
i=t.index("                        did,"+nl,i); t=t[:i]+"                        self.did_rel(d),"+nl+t[i+len("                        did,"+nl):]
i=t.index('                        by.join(","),'); t=t[:i]+"                        by,"+t[i+len('                        by.join(","),'):]
open(E,'w',encoding='utf8',newline='').write(t)
ed('core-rs/examples/decide.rs',[('''        // and the share of its life each fires on the other (`in_reach`) and the duel's exchange (`duel_exchange`), the two
        // the lab's record is set against: Stumpies read `@0.00` on Sumos (sim shot18 f=46022) and their one shared kill
        // counted as beating the forecast
''','''        // and the share of its life each fires on the other (`in_reach`)
'''),('format!("{}={:.2}/{:.3}", t.name, b.in_reach(a, t), b.duel_exchange(a, t))','format!("{}={:.2}", t.name, b.in_reach(a, t))'),('"reach/x {} vs {}"','"reach {} vs {}"')])
