# v1a268: "those at hand win" names whom it counted on both sides
p='core-rs/src/brain/army.rs'
raw=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in raw; s=raw.replace('\r\n','\n')
E=[("""                        here.iter()
                            .map(|&(k, w)| format!("{}:{w:.2}", self.def(k).map_or("?", |d| d.name.as_str())))
                            .collect::<Vec<_>>()
                            .join(","),
                        (f - self.army.raid_sent) as f32 / FPS""","""                        self.kinds_said(&here),
                        (f - self.army.raid_sent) as f32 / FPS"""),
("""                "n={} at=({:.0},{:.0}) foes={count:.0} near={:.0} of {} now={now:.0}s",
                party.len(), at.x, at.z, near.iter().map(|x| x.1).sum::<f32>().abs(), may.len()
""","""                "n={} at=({:.0},{:.0}) foes={count:.0} near={:.0} of {} now={now:.0}s by=[{}] of=[{}]",
                party.len(), at.x, at.z, near.iter().map(|x| x.1).sum::<f32>().abs(), may.len(),
                self.kinds_said(&super::econ::merge_kinds(&near)), self.kinds_said(&foe)
"""),
("""    /// Whether every ally's unit called to the goal stands at the leg,""","""    /// Kinds and how many of each, for a log line. v1a268 37:44: "those at hand win", 4 against 21, and no word of who the 4 were
    fn kinds_said(&self, kinds: &[(i32, f32)]) -> String {
        kinds.iter().map(|&(k, w)| format!("{}:{w:.2}", self.def(k).map_or("?", |d| d.name.as_str()))).collect::<Vec<_>>().join(",")
    }

    /// Whether every ally's unit called to the goal stands at the leg,""")]
bad=[(s.count(a),a[:70]) for a,_ in E if s.count(a)!=1]
assert not bad,bad
for a,b in E: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('written')
