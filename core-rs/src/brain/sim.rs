//! Our economy played forward, second by second, by the engine's own rules: what a player reads off the bars and works
//! out in their head ("start the lab now and energy runs dry in 20 s").
//!
//! Why a simulation and not a formula: the forecasts before it folded time into averages, one correction at a time -
//! the stock spread over a job it would already be gone for (rs119: a store of 583 against a net draw of ~35/s ran dry
//! in ~17 s), a Tidal half built counted as income, the lab about to be built missing from the energy demand (rs120 at
//! 0:49: `short=0.0` on a demand of 84.8 against 50 made, energy at 0 by 2:00 with 737 metal banked), metal pace read
//! off one frame. Each took a game to find. Here time is explicit: jobs start when their builder arrives, draw while
//! they run, end when paid, and add their income when they stand.
//!
//! The engine's rules used (Spring/Recoil): a job draws build power x cost / build time of each resource per second;
//! short of a resource, every consumer gets the share that income and stock cover (a stall slows all, it stops none);
//! upkeep is paid first; a store holds at most its capacity and the rest is lost. Converters run on energy stock only.
//! Every number comes from the State, which `Brain::sim_state` fills from the unit defs and the live game.

/// One consumer: a builder's job, or a lab making units.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    /// seconds until it begins to draw (a builder walking to its site)
    pub start: f32,
    /// metal/s and energy/s it draws fully supplied
    pub m: f32,
    pub e: f32,
    /// build seconds it still needs at full supply; infinite for a lab producing all along
    pub left: f32,
    /// metal/s and energy/s it adds once it stands
    pub gives_m: f32,
    pub gives_e: f32,
    /// once it stands, what it draws itself from then on (a lab we are building starts producing: rs122 0:40-1:00, the
    /// store forecast full at 1100 while the Bot Lab finished and drained it to 0 in the 30 s)
    pub then_m: f32,
    pub then_e: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub m: f32,
    pub e: f32,
    pub m_sto: f32,
    pub e_sto: f32,
    /// what stands makes per second (gross: extractors, solars, the commander)
    pub m_make: f32,
    pub e_make: f32,
    /// energy/s standing units draw whatever is built (extractors, radar)
    pub e_upkeep: f32,
    /// energy/s our converters can take, and the metal each energy turns into
    pub conv_e: f32,
    pub conv_m_per_e: f32,
    /// the share of the energy store above which BAR's converter gadget runs them (team rules param `mmLevel`): below
    /// it they stand idle. Taken as running on any stock, they drained 140/s in the model and its 30 s forecast read
    /// the store empty against 1200-1700 true (rs122 7:00-9:00, energy bias -774 over 108 states)
    pub conv_level: f32,
    pub flows: Vec<Flow>,
}

/// The builders of a plan and the jobs they take: the commander takes the first job in the order, and every builder that
/// comes free - the commander done with a job, or a constructor the plan's lab has just made - takes the next one not yet
/// taken. The lab makes a constructor while a job waits that no builder has taken; with none waiting, it makes the army.
/// A plan without it has the commander build every job alone, and every first job then scored within 3% of the others: the
/// lab's constructors taking the far extractors while the commander stays home were not in any plan (rs149 f=0: nine jobs,
/// the last done at 318 s by the commander; the winner's corner extractor went up by a Construction Bot at 2:31, 1415ee6a
/// team 0)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Crew {
    /// the flows in the order builders take them (their `start` is set when one is taken)
    pub pool: Vec<usize>,
    /// seconds the commander walks from where it stands to each pool job, and from a pool job to another (commander's speed)
    pub first_walk: Vec<f32>,
    pub walk: Vec<Vec<f32>>,
    /// the pool job that is the lab making constructors
    pub lab: Option<usize>,
    /// metal one constructor costs; its build power over the commander's (the pool's flows are at the commander's); the
    /// commander's speed over the constructor's
    pub unit_m: f32,
    pub power: f32,
    pub slow: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    /// stores at the end
    pub m: f32,
    pub e: f32,
    /// spent on the flows, and thrown away for want of room
    pub m_spent: f32,
    pub m_waste: f32,
    pub e_waste: f32,
    /// energy/s missing: the energy the flows wanted and did not get, over the time
    pub e_missing: f32,
    pub m_missing: f32,
    /// when each flow was done (seconds from now), infinite if not within the time
    pub done: Vec<f32>,
    /// metal each flow spent producing (a lab making units, once it stands): what a lab is worth is what the energy and
    /// metal of the plan let it make, not what today's economy would
    pub made: Vec<f32>,
    /// `made`, each metal for the share of the run it stands after it is made (made at t of `secs`: 1 - t/secs): the
    /// measure every job is given (econ.rs order search, value x the share of the horizon it stands). Counted whole, a
    /// fighter made at 5:00 was worth one made at 1:30, and plans that put the lab last lost nothing for it (rs167 0:49:
    /// lab first `made=4948`, the lab done at 173 s `made=5367`; radar first, no fighter until 3:22)
    pub stood: Vec<f32>,
    /// constructors the plan's lab made (Crew)
    pub builders: usize,
    /// stores at each whole second
    pub m_path: Vec<f32>,
    pub e_path: Vec<f32>,
}

/// One engine second is 30 frames; a second's step keeps the error under a frame's draw for anything we build (the
/// shortest job, a Solar by the commander, takes ~10 s).
const STEP: f32 = 1.0;

impl State {
    pub fn run(&self, secs: f32) -> Out {
        self.run_after(secs, &[])
    }

    /// `run`, with jobs queued behind one another: `after[i] = Some((j, walk))` starts flow i `walk` seconds after flow j
    /// is done, as one builder goes from one job to the next. A stall that slows the first pushes the rest back, which
    /// fixed starts did not show (the opening's order is searched on this: rs145, the lab at 1:08 made its first
    /// Construction Bot in 71 s on 30 energy/s; the winner's, fed by two Tidals, in 13 s - 1415ee6a team 0)
    pub fn run_after(&self, secs: f32, after: &[Option<(usize, f32)>]) -> Out {
        self.go(secs, after, None)
    }

    /// `run`, with the plan's jobs taken by its builders as they come free (Crew)
    pub fn run_crew(&self, secs: f32, crew: &Crew) -> Out {
        self.go(secs, &[], Some(crew))
    }

    fn go(&self, secs: f32, after: &[Option<(usize, f32)>], crew: Option<&Crew>) -> Out {
        let mut s = self.clone();
        // builders: (busy with this pool job, the pool job it last stood at, a constructor)
        struct Hand {
            job: Option<usize>,
            at: Option<usize>,
            con: bool,
        }
        let mut hands = vec![Hand {
            job: None,
            at: None,
            con: false,
        }];
        let mut taken = 0usize;
        let mut toward = 0.0f32;
        if let Some(c) = crew {
            for &i in &c.pool {
                if i < s.flows.len() {
                    s.flows[i].start = f32::INFINITY;
                }
            }
        }
        for (i, a) in after.iter().enumerate() {
            if a.is_some() && i < s.flows.len() {
                s.flows[i].start = f32::INFINITY;
            }
        }
        let mut out = Out {
            done: vec![f32::INFINITY; s.flows.len()],
            made: vec![0.0; s.flows.len()],
            stood: vec![0.0; s.flows.len()],
            ..Default::default()
        };
        let mut t = 0.0;
        while t < secs {
            let dt = STEP.min(secs - t);
            if let Some(c) = crew {
                for h in hands.iter_mut().filter(|h| h.job.is_none()) {
                    let Some(&i) = c.pool.get(taken) else { break };
                    let w = match h.at {
                        None => c.first_walk.get(taken).copied().unwrap_or(0.0),
                        Some(a) => c
                            .walk
                            .get(a)
                            .and_then(|r| r.get(taken))
                            .copied()
                            .unwrap_or(0.0),
                    };
                    let f = &mut s.flows[i];
                    if h.con {
                        f.m *= c.power;
                        f.e *= c.power;
                        f.left /= c.power.max(f32::EPSILON);
                        f.start = t + w * c.slow;
                    } else {
                        f.start = t + w;
                    }
                    h.job = Some(taken);
                    taken += 1;
                }
            }
            // upkeep first
            let e_avail0 = s.e + s.e_make * dt;
            let up = (s.e_upkeep * dt).min(e_avail0);
            let e_avail = e_avail0 - up;
            let m_avail = s.m + s.m_make * dt;
            // what the flows running now want
            let live: Vec<usize> = (0..s.flows.len())
                .filter(|&i| s.flows[i].start <= t && s.flows[i].left > 0.0)
                .collect();
            let (wm, we) = live.iter().fold((0.0, 0.0), |a, &i| {
                (a.0 + s.flows[i].m * dt, a.1 + s.flows[i].e * dt)
            });
            let pace_m = if wm > 0.0 {
                (m_avail / wm).min(1.0)
            } else {
                1.0
            };
            let pace_e = if we > 0.0 {
                (e_avail / we).min(1.0)
            } else {
                1.0
            };
            let pace = pace_m.min(pace_e);
            out.m_missing += wm * (1.0 - pace) / secs.max(f32::EPSILON);
            out.e_missing += we * (1.0 - pace) / secs.max(f32::EPSILON);
            let mut m = m_avail - wm * pace;
            let mut e = e_avail - we * pace;
            out.m_spent += wm * pace;
            for &i in &live {
                let f = &mut s.flows[i];
                if f.left.is_infinite() {
                    let spent = f.m * dt * pace;
                    // what the lab makes stands from the middle of the step on, a constructor as a fighter: both are its
                    // metal kept as a unit. Counted for fighters alone, every constructor the crew made was metal lost, and
                    // the plans that put the lab first (whose jobs wait for its constructors) read lowest (rs172 f=510-1920:
                    // `lab@2384,1408:got=5687[lab0 b1]` against 6150 for the lab fourth, b0; the lab went up at 2:13)
                    out.stood[i] +=
                        spent * (1.0 - (t + dt / 2.0) / secs.max(f32::EPSILON)).max(0.0);
                    match crew.filter(|c| {
                        c.lab.and_then(|l| c.pool.get(l)) == Some(&i)
                            && taken < c.pool.len()
                            && c.unit_m > 0.0
                    }) {
                        Some(c) => {
                            toward += spent;
                            if toward >= c.unit_m {
                                toward -= c.unit_m;
                                hands.push(Hand {
                                    job: None,
                                    at: c.lab,
                                    con: true,
                                });
                                out.builders += 1;
                            }
                        }
                        None => {
                            out.made[i] += spent;
                        }
                    }
                }
                let before = f.left;
                f.left -= dt * pace;
                if f.left <= 0.0 && before > 0.0 {
                    // done inside the step: at the part of it the remaining work took
                    out.done[i] = t + dt * (before / (dt * pace).max(f32::EPSILON)).min(1.0);
                    s.m_make += f.gives_m;
                    s.e_make += f.gives_e;
                    if f.then_m > 0.0 || f.then_e > 0.0 {
                        *f = Flow {
                            start: 0.0,
                            m: f.then_m,
                            e: f.then_e,
                            left: f32::INFINITY,
                            gives_m: 0.0,
                            gives_e: 0.0,
                            then_m: 0.0,
                            then_e: 0.0,
                        };
                    }
                }
            }
            if let Some(c) = crew {
                for h in hands.iter_mut() {
                    if let Some(j) = h.job.filter(|&j| out.done[c.pool[j]].is_finite()) {
                        h.job = None;
                        h.at = Some(j);
                    }
                }
            }
            for (f, a) in s.flows.iter_mut().zip(after) {
                if let Some((j, walk)) = *a {
                    if f.start.is_infinite() && out.done.get(j).is_some_and(|d| d.is_finite()) {
                        f.start = out.done[j] + walk;
                    }
                }
            }
            // converters on what is left in stock
            let conv = (s.conv_e * dt).min((e - s.conv_level * s.e_sto).max(0.0));
            e -= conv;
            m += conv * s.conv_m_per_e;
            out.m_waste += (m - s.m_sto).max(0.0);
            out.e_waste += (e - s.e_sto).max(0.0);
            s.m = m.clamp(0.0, s.m_sto);
            s.e = e.clamp(0.0, s.e_sto);
            t += dt;
            out.m_path.push(s.m);
            out.e_path.push(s.e);
        }
        out.m = s.m;
        out.e = s.e;
        out
    }

    /// The state as one log line (`[ANV-SIM]`), read back by `examples/sim_check.rs` to play the model again offline.
    pub fn line(&self) -> String {
        let flows: Vec<String> = self
            .flows
            .iter()
            .map(|f| {
                format!(
                    "{:.1}:{:.2}:{:.2}:{:.1}:{:.2}:{:.2}:{:.2}:{:.2}",
                    f.start, f.m, f.e, f.left, f.gives_m, f.gives_e, f.then_m, f.then_e
                )
            })
            .collect();
        format!(
            "m={:.1}/{:.0} e={:.1}/{:.0} make={:.2}/{:.2} upkeep={:.2} conv={:.1}/{:.4} level={:.3} flows={}",
            self.m, self.m_sto, self.e, self.e_sto, self.m_make, self.e_make, self.e_upkeep, self.conv_e, self.conv_m_per_e, self.conv_level,
            if flows.is_empty() { "-".to_string() } else { flows.join(";") }
        )
    }

    pub fn parse(s: &str) -> Option<State> {
        let get = |k: &str| {
            s.split_whitespace()
                .find_map(|w| w.strip_prefix(k).map(|v| v.to_string()))
        };
        let pair = |k: &str| -> Option<(f32, f32)> {
            let v = get(k)?;
            let (a, b) = v.split_once('/')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        };
        let (m, m_sto) = pair("m=")?;
        let (e, e_sto) = pair("e=")?;
        let (m_make, e_make) = pair("make=")?;
        let e_upkeep = get("upkeep=")?.parse().ok()?;
        let (conv_e, conv_m_per_e) = pair("conv=")?;
        // states logged before the level was (rs122) read as converting on any stock
        let conv_level = get("level=").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let fl = get("flows=")?;
        let flows = if fl == "-" {
            vec![]
        } else {
            fl.split(';')
                .map(|f| {
                    let v: Vec<f32> = f
                        .split(':')
                        .map(|x| x.parse().unwrap_or(f32::INFINITY))
                        .collect();
                    // six fields before labs-to-be were followed (rs122)
                    (v.len() == 6 || v.len() == 8).then(|| Flow {
                        start: v[0],
                        m: v[1],
                        e: v[2],
                        left: v[3],
                        gives_m: v[4],
                        gives_e: v[5],
                        then_m: *v.get(6).unwrap_or(&0.0),
                        then_e: *v.get(7).unwrap_or(&0.0),
                    })
                })
                .collect::<Option<Vec<_>>>()?
        };
        Some(State {
            m,
            e,
            m_sto,
            e_sto,
            m_make,
            e_make,
            e_upkeep,
            conv_e,
            conv_m_per_e,
            conv_level,
            flows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> State {
        State {
            m: 100.0,
            e: 100.0,
            m_sto: 1000.0,
            e_sto: 1000.0,
            m_make: 2.0,
            e_make: 25.0,
            e_upkeep: 0.0,
            conv_e: 0.0,
            conv_m_per_e: 0.0,
            conv_level: 0.0,
            flows: vec![],
        }
    }

    #[test]
    fn a_stall_slows_every_job_by_the_same_share() {
        // a job drawing 10 m/s and 50 e/s on 25 e/s made, metal plenty: the energy stock goes first, then every
        // second runs at the half energy covers (and metal is spent at that pace too)
        let mut s = State {
            m: 1000.0,
            ..base()
        };
        s.flows.push(Flow {
            start: 0.0,
            m: 10.0,
            e: 50.0,
            left: 30.0,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 0.0,
            then_e: 0.0,
        });
        let o = s.run(30.0);
        assert!(
            o.done[0].is_infinite(),
            "a 30 s job short of energy cannot finish in 30 s"
        );
        assert!(o.e < 1.0, "energy runs dry");
        assert!(
            (o.m_spent - (100.0 + 25.0 * 30.0) / 5.0).abs() < 1.0,
            "metal spent at the energy's pace: {}",
            o.m_spent
        );
    }

    #[test]
    fn a_producer_adds_its_income_once_it_stands() {
        let mut s = State {
            e_sto: 1e6,
            ..base()
        };
        s.flows.push(Flow {
            start: 2.0,
            m: 1.0,
            e: 0.0,
            left: 5.0,
            gives_m: 0.0,
            gives_e: 80.0,
            then_m: 0.0,
            then_e: 0.0,
        });
        let o = s.run(20.0);
        assert!((o.done[0] - 7.0).abs() < 0.01, "{:?}", o.done);
        assert!(o.e > 100.0 + 25.0 * 20.0 + 80.0 * 12.0, "{}", o.e);
    }

    #[test]
    fn a_lab_makes_what_its_energy_lets_it() {
        // a lab up in 5 s, producing at 2 m/s and 40 e/s on 25 e/s made: from then it runs on the 125 energy banked
        // while it went up and the 25/s made, 2 metal for each 40 energy
        let mut s = State {
            e: 0.0,
            m: 1000.0,
            ..base()
        };
        s.flows.push(Flow {
            start: 0.0,
            m: 0.0,
            e: 0.0,
            left: 5.0,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 2.0,
            then_e: 40.0,
        });
        let o = s.run(25.0);
        assert!(
            (o.made[0] - (25.0 * 5.0 + 25.0 * 20.0) * 2.0 / 40.0).abs() < 0.5,
            "{:?}",
            o.made
        );
    }

    #[test]
    fn a_lab_s_units_count_for_the_share_of_the_run_they_stand() {
        // a lab standing from the start, 2 m/s with metal and energy plenty: made evenly over 40 s, each metal stands on
        // average half the run, so `stood` is half of `made`; a lab up only at 20 s makes half as much, all of it late
        let lab = |left: f32| Flow {
            start: 0.0,
            m: 0.0,
            e: 0.0,
            left,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 2.0,
            then_e: 0.0,
        };
        let mut s = State {
            e: 1000.0,
            m: 1000.0,
            ..base()
        };
        s.flows.push(Flow {
            left: f32::INFINITY,
            m: 2.0,
            ..lab(0.0)
        });
        let o = s.run(40.0);
        assert!(
            (o.made[0] - 80.0).abs() < 0.5 && (o.stood[0] - 40.0).abs() < 0.5,
            "{o:?}"
        );
        let mut s2 = State {
            e: 1000.0,
            m: 1000.0,
            ..base()
        };
        s2.flows.push(lab(20.0));
        let o2 = s2.run(40.0);
        assert!(
            o2.stood[0] < o.stood[0] / 3.0,
            "{:?} vs {:?}",
            o2.stood,
            o.stood
        );
    }

    #[test]
    fn a_queued_job_starts_after_the_one_before_and_its_walk() {
        let mut s = State {
            e_sto: 1e6,
            ..base()
        };
        s.flows.push(Flow {
            start: 0.0,
            m: 0.0,
            e: 0.0,
            left: 5.0,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 0.0,
            then_e: 0.0,
        });
        s.flows.push(Flow {
            start: 0.0,
            m: 0.0,
            e: 0.0,
            left: 3.0,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 0.0,
            then_e: 0.0,
        });
        let o = s.run_after(20.0, &[None, Some((0, 4.0))]);
        assert!(
            (o.done[0] - 5.0).abs() < 0.01 && (o.done[1] - 12.0).abs() < 1.01,
            "{:?}",
            o.done
        );
    }

    #[test]
    fn a_lab_s_constructor_takes_the_job_the_commander_would_reach_last() {
        // the commander puts up a lab (5 s), then a 20 s job; the lab makes a constructor for the 10 metal it spends in 5 s
        // and it takes the third job while the commander builds the second: the third is done near 31 s, not 46 s
        let mut s = State {
            m: 1000.0,
            e: 1000.0,
            e_sto: 1e6,
            m_sto: 1e6,
            ..base()
        };
        s.flows.push(Flow {
            start: 0.0,
            m: 0.0,
            e: 0.0,
            left: 5.0,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 2.0,
            then_e: 0.0,
        });
        for _ in 0..2 {
            s.flows.push(Flow {
                start: 0.0,
                m: 0.0,
                e: 0.0,
                left: 20.0,
                gives_m: 0.0,
                gives_e: 0.0,
                then_m: 0.0,
                then_e: 0.0,
            });
        }
        let c = Crew {
            pool: vec![0, 1, 2],
            first_walk: vec![0.0; 3],
            walk: vec![vec![0.0; 3]; 3],
            lab: Some(0),
            unit_m: 10.0,
            power: 1.0,
            slow: 1.0,
        };
        let o = s.run_crew(60.0, &c);
        assert_eq!(o.builders, 1);
        assert!(o.done[2] < 33.0 && o.done[1] < 28.0, "{:?}", o.done);
        // with no job waiting, the lab makes the army
        assert!(o.made[0] > 2.0 * 20.0, "{:?}", o.made);
    }

    #[test]
    fn the_line_reads_back() {
        let mut s = base();
        s.flows.push(Flow {
            start: 1.5,
            m: 3.0,
            e: 20.0,
            left: f32::INFINITY,
            gives_m: 0.0,
            gives_e: 0.0,
            then_m: 0.0,
            then_e: 0.0,
        });
        let p = State::parse(&s.line()).unwrap();
        assert_eq!(p.flows.len(), 1);
        assert!(p.flows[0].left.is_infinite());
    }
}
