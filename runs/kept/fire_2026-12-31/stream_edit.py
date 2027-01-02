# Edit: energy streams to the ally whose metal stands idle for want of it
def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/team.rs',[
('''    /// what allies have sent it since
    sent: [f32; 2],
}
''','''    /// what allies have sent it since
    sent: [f32; 2],
    /// the energy a second its idle metal needs to be spent (`energy_wanted`), and the store it is paid into
    wants_e: f32,
    e_sto: f32,
    /// the energy a second it sends each ally until it says otherwise (`streams`)
    gives: Vec<(i32, f32)>,
}
'''),
('''/// The needs of `team`'s allies as numbers, five a team: its number, then price and lack of metal and of energy. A need
/// from a later frame is an earlier game's
''','''/// The needs of `team`'s allies as numbers, eight a team: its number, then price and lack of metal and of energy, the energy a second
/// its idle metal wants, its energy store, and the energy a second it sends `team`. A need from a later frame is an earlier game's
'''),
('''                [x.team as f32, x.price[0], x.lacks(0, frame), x.price[1], x.lacks(1, frame)].map(|v| v as f64)
''','''                // (one that told nothing for so long has died, or has no more to say: nothing comes from it)
                let gives = if frame - x.frame > SILENT { 0.0 } else { x.gives.iter().filter(|s| s.0 == team).map(|s| s.1).sum() };
                [x.team as f32, x.price[0], x.lacks(0, frame), x.price[1], x.lacks(1, frame), x.wants_e, x.e_sto, gives].map(|v| v as f64)
'''),
('''/// Who gets how much of what we can spare: the ally''','''/// The energy a second a player wants from its allies: what its idle metal (`idle_m`, no job of its forecast takes it in `span` seconds)
/// costs to spend at `e_per_m`, the energy for each metal of what it has built so far, less what it has over itself (`over`); what it is
/// sent already (`given`) is in its forecast and so still wanted. The forecast's own shortage never said it: a job refused for energy is
/// in no forecast. v1a269 at 35:00: T1 with 33,011 of 33,100 metal told a lack of 57 energy, while T0 had 41,599 to spare
pub fn energy_wanted(idle_m: f32, e_per_m: f32, span: f32, given: f32, over: f32) -> f32 {
    (idle_m * e_per_m / span.max(1.0) + given - over).max(0.0)
}

/// Who gets how much a second of the energy we have over (`over`): each what it wants, and where that is more than there is, all the
/// same part of it
pub fn streams(over: f32, wants: &[(i32, f32)]) -> Vec<(i32, f32)> {
    let all: f32 = wants.iter().map(|w| w.1).sum();
    if all <= 0.0 || over <= 0.0 {
        return Vec::new();
    }
    let part = (over / all).min(1.0);
    wants.iter().filter(|w| w.1 > 0.0).map(|w| (w.0, w.1 * part)).collect()
}

/// Who gets how much of what we can spare: the ally'''),
('''        let first = |v: &[f32]| v.iter().take(span).copied().collect::<Vec<f32>>();
''','''        let first = |v: &[f32]| v.iter().take(span).copied().collect::<Vec<f32>>();
        // what we have over a second: thrown away in the forecast, and what of the store no job takes
        let over = (eco.e_thrown.iter().take(span).sum::<f32>() + eco.spare[1]) / span as f32;
        let built = self.world.own.values().filter_map(|o| self.def(o.def)).fold([0.0f32; 2], |a, d| [a[0] + d.cost_m, a[1] + d.cost_e]);
        let wants_e = energy_wanted(eco.spare[0], built[1] / built[0].max(1.0), span as f32, self.given_e, over);
'''),
('''            sent: [0.0; 2],
        };
''','''            sent: [0.0; 2],
            wants_e,
            e_sto: eco.e_sto,
            gives: self.giving.iter().map(|s| (s.0, s.1)).collect(),
        };
'''),
('''        self.allies_lack_e = seen.as_chunks::<5>().0.iter().map(|c| c[4] as f32).sum::<f32>() / eco.run_plan.max(1.0);
''','''        let rows = seen.as_chunks::<8>().0;
        self.allies_lack_e = rows.iter().map(|c| c[4] as f32 / eco.run_plan.max(1.0) + c[5] as f32).sum::<f32>();
        // what they send us is income like our own (`Eco::e_inc`, the forecast's `e_make`)
        self.given_e = rows.iter().map(|c| c[7] as f32).sum();
        // and what we have over goes to those whose metal stands idle for want of it, as it is made (`stream_on`)
        let wants: Vec<(i32, f32)> = rows.iter().map(|c| (c[0] as i32, c[5] as f32)).collect();
        let was: Vec<i32> = self.giving.iter().map(|s| s.0).collect();
        self.giving = streams((over - self.given_e).max(0.0), &wants)
            .into_iter()
            .map(|(to, e)| (to, e, rows.iter().find(|c| c[0] as i32 == to).map_or(0.0, |c| c[6] as f32)))
            .collect();
        self.give_floor = eco.e_cur - eco.spare[1];
        let gives: Vec<(i32, f32)> = self.giving.iter().map(|s| (s.0, s.1)).collect();
        if !gives.is_empty() || !was.is_empty() {
            let told: String = gives.iter().map(|s| format!("{:.0}/s to={} ", s.1, s.0)).collect();
            g.log(&format!("[ANV-TEAM] f={frame} stream e={told}over={over:.0} given={:.0} wants={wants_e:.0}", self.given_e));
        }
        NEEDS.with(|n| {
            for a in n.borrow_mut().iter_mut().filter(|a| (a.ally, a.team) == (ally, team)) {
                a.gives.clone_from(&gives);
            }
        });
'''),
('''                .as_chunks::<5>()
                .0
''','''                .as_chunks::<8>()
                .0
'''),
('''    /// In a test game with one leader (`one_leader`), whether we''','''    /// Sends the allies their streams (`streams`): half its store a time, so none runs dry between two, once a second at the most. Only
    /// down to what our own jobs take of our store. Sent once a round instead, ten seconds, a store of 2,450 took 245 a second at best
    pub(crate) fn stream_on(&mut self, g: &Game) {
        let Some(every) = self.giving.iter().map(|s| s.2 / (2.0 * s.1).max(1.0)).reduce(f32::min) else { return };
        let round = army::REDECIDE_FRAMES as f32 / FPS;
        let secs = self.streamed_at.map_or(1.0, |f| (g.frame - f) as f32 / FPS).min(round);
        if secs < every.clamp(1.0, round) {
            return;
        }
        self.streamed_at = Some(g.frame);
        let mut have = (g.current(g.res_e) - self.give_floor).max(0.0);
        for &(to, rate, _) in &self.giving {
            let x = (rate * secs).min(have).floor();
            if x >= 1.0 && g.send_resource(g.res_e, x, to) {
                have -= x;
            }
        }
    }

    /// In a test game with one leader (`one_leader`), whether we'''),
('''    // a need is met once, and ends with the seconds it was forecast for (a team that died asks for nothing)
''','''    /// v1a269 at 35:00: 33,000 metal idle beside an ally throwing 12,000 energy a second away. The opposite: one that spends its metal, or
    /// has the energy itself, wants none, and what is short is shared alike
    #[test]
    fn idle_metal_asks_for_the_energy_to_spend_it() {
        let w = energy_wanted(33_000.0, 12.0, 60.0, 0.0, 0.0);
        assert!((w - 6600.0).abs() < 1.0, "{w}");
        assert_eq!(streams(12_000.0, &[(1, w), (2, 0.0)]), [(1, w)]);
        assert_eq!(energy_wanted(0.0, 12.0, 60.0, 0.0, 0.0), 0.0);
        assert_eq!(energy_wanted(33_000.0, 12.0, 60.0, 0.0, 7_000.0), 0.0);
        assert_eq!(streams(300.0, &[(1, 400.0), (2, 200.0)]), [(1, 200.0), (2, 100.0)]);
        assert!(streams(0.0, &[(1, 400.0)]).is_empty());
    }

    /// What one sends is told to who gets it, not to the others, and no longer once the sender is silent
    #[test]
    fn a_stream_is_told_to_who_gets_it() {
        forget();
        NEEDS.with(|n| n.borrow_mut().push(Need { ally: 0, team: 0, frame: 900, gives: vec![(1, 500.0)], ..Default::default() }));
        assert_eq!(needs(0, 1, 930)[7], 500.0);
        assert_eq!(needs(0, 2, 930)[7], 0.0);
        assert_eq!(needs(0, 1, 901 + SILENT)[7], 0.0);
        forget();
    }

    // a need is met once, and ends with the seconds it was forecast for (a team that died asks for nothing)
'''),
])
go('core-rs/src/brain/mod.rs',[
('''    pub allies_lack_e: f32,
''','''    pub allies_lack_e: f32,
    /// The energy a second our allies send us (`team::streams`): income in our forecast
    pub given_e: f32,
    /// What we send a second: ally, energy, its store (`stream_on`); down to this much of ours, last sent at this frame
    pub giving: Vec<(i32, f32, f32)>,
    pub give_floor: f32,
    pub streamed_at: Option<i32>,
'''),
('''            allies_lack_e: 0.0,
''','''            allies_lack_e: 0.0,
            given_e: 0.0,
            giving: Vec::new(),
            give_floor: 0.0,
            streamed_at: None,
'''),
('''        self.pay_on(g);
''','''        self.pay_on(g);
        // and so is the energy an ally's idle metal waits for
        self.stream_on(g);
'''),
])
go('core-rs/src/brain/econ.rs',[
('''            self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def)).map(|d| energy_rate(d, g)).sum()
        };
        // surplus energy is metal only''','''            self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def)).map(|d| energy_rate(d, g)).sum()
        };
        // with what allies send (`team::streams`): the engine counts no gift as income
        let e_inc = e_inc + self.given_e;
        // surplus energy is metal only'''),
('''        let e_make = if g.income(g.res_e) > 0.0 { g.income(g.res_e) } else { e_full };
''','''        let e_make = if g.income(g.res_e) > 0.0 { g.income(g.res_e) } else { e_full } + self.given_e;
'''),
])
