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
//! upkeep is not paid first: it asks beside the builders (Recoil `CUnit::SlowUpdate`, all or nothing every 15 frames),
//! so a shortage cuts it by the same share, and the extractors' metal with it (rs052: metal 11.2 -> 6.6/s); a store holds at most its capacity and the rest is lost. Converters run on energy stock only.
//! Every number comes from the State, which `Brain::sim_state` fills from the unit defs and the live game.

/// One consumer: a builder's job, or a lab making units.
#[derive(Clone, Debug, Default, PartialEq)]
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
    /// metal and energy storage it adds once it stands (a Solar +50 energy: gate08 f=450 `e=1050.0/1050`; the forecast kept
    /// the store at 1000, read the full store as news and threw the commander's plan away four times in the first
    /// minute, each replan a Solar before the lab)
    pub sto_m: f32,
    pub sto_e: f32,
    /// when its builder was made (frame; `NEW` for one made after now): the engine takes the builders' steps in that order, a round at a time,
    /// each a whole step or none (Recoil `CUnitHandler::AddUnit` `activeUnits.push_back`, `UpdateUnits` in that order;
    /// `CUnit::AddBuildPower`: `HaveResources` or only `resPull`), so a shortage stops the youngest, not every job a share
    pub rank: f32,
    /// its builder is on BAR's low build priority (`Brain::low`, `priorities`): the game lets it build only while its whole
    /// draw fits beside the full draw of every builder on high, and all but stops it otherwise (`unit_builder_priority.lua`
    /// `UpdatePassiveBuilders`). Left out, a shortage was shared by age whatever we had switched: v1a143 f=55950-56700, the
    /// Gantry's builder on low drew 36 metal and 283 energy a second in every forecast while the frame decayed (45 s left,
    /// then 53), and the energy store 30 s ahead was told worse than "it stays as it is" (855 against 506 at the third team)
    pub low: bool,
    /// metal handed back in one lump when it ends: a reclaim (BAR `modrules.lua` reclaim: `unitMethod = 1`, the unit's
    /// whole metal cost at the end, no energy). Left out, the lab or turret we eat came back unforeseen: the forecast's
    /// store stayed below full while the world's filled (self113 27:00-27:30: 2 Bot Labs and 2 Construction Turrets
    /// eaten, ~1,400 metal; the forecast ended 3,656 below the truth, 570 of it draw)
    pub back_m: f32,
    /// metal/s it brings while it runs, at no cost: a builder reclaiming wrecks (BAR's feature reclaim pays as it goes,
    /// play.rs `wreck_on`; Recoil `CTeam::AddMetal` counts it as income). Left out, the forecast read builds fed by 14
    /// reclaimers (~90 m/s against an income of 34) as starved of metal, so drawing a quarter of their energy, and held the
    /// energy store at 3,739 where the truth ran it to 539 in 30 s (sim shot2 18:15, the stall stop at 18:47)
    pub makes_m: f32,
    /// energy/s a converter converts once up, above the store's level (`State::conv_e`)
    pub conv_e: f32,
    /// whose draw it is (`WHO_*`): the energy-by-origin log (`[ANV-EUSE]`), and which jobs a walking builder carries on
    /// from in the metal-short forecast (`State::carry_on`, `next_done`). The run itself reads nothing of it
    pub who: u8,
}

impl Flow {
    /// Whether it draws on the energy store for good: it costs energy and makes none (one that makes some answers a shortage)
    fn takes_energy(&self) -> bool {
        self.e > 0.0 && self.gives_e <= 0.0
    }
}

/// a flow's origin (`Flow::who`): the commander's build, a constructor's or resurrector's, a turret's, a lab's production,
/// a raise
pub const WHO_COM: u8 = 1;
pub const WHO_CON: u8 = 2;
pub const WHO_NANO: u8 = 3;
pub const WHO_LAB: u8 = 4;
pub const WHO_RAISE: u8 = 5;

/// The rank of a builder made after the state was taken: younger than every unit there
pub const NEW: f32 = f32::MAX;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// record the gap paths (`Out::e_gap`, `m_gap`, `m_spill`): the economy's own forecast and the lab's read them,
    /// the plan search's hundreds of runs a pick don't (gate15 replayed, 20:00: 265 runs in one search, 0.13 -> 0.16 ms
    /// a run with them recorded)
    pub gaps: bool,
    /// the build power assisting each producing lab of ours, by the lab's id (`Brain::sim_state`, from the engine's
    /// orders): not run, read by the lab's pick for what its next unit draws (`Brain::lab_picks`)
    pub help: std::collections::BTreeMap<i32, f32>,
    /// the helpers on their way to each lab, by its id: the second the frame each is on now is done (and its walk), and
    /// its build power (`Brain::sim_state`, from the engine's orders); read as `help` is
    pub coming: std::collections::BTreeMap<i32, Vec<(f32, f32)>>,
    pub m: f32,
    pub e: f32,
    pub m_sto: f32,
    pub e_sto: f32,
    /// what stands makes per second (gross: extractors, solars, the commander)
    pub m_make: f32,
    pub e_make: f32,
    /// energy/s standing units draw whatever is built (extractors, radar)
    pub e_upkeep: f32,
    /// of `m_make`, the metal/s made only while its upkeep is paid: the extractors' (Recoil `CUnit::SlowUpdate`:
    /// `if (UseResources(positiveUpkeep * 0.5f)) ... AddResources({metalExtract * 0.5f, 0})`)
    pub m_upkept: f32,
    /// energy/s our converters can take, and the metal each energy turns into
    pub conv_e: f32,
    pub conv_m_per_e: f32,
    /// the share of the energy store above which BAR's converter gadget runs them (team rules param `mmLevel`): below
    /// it they stand idle. Taken as running on any stock, they drained 140/s in the model and its 30 s forecast read
    /// the store empty against 1200-1700 true (rs122 7:00-9:00, energy bias -774 over 108 states)
    pub conv_level: f32,
    pub flows: Vec<Flow>,
    /// the jobs our builders' plans hold after the one they are on (`Brain::plan_after`): `after[i] = Some((j, walk))`
    /// starts flow i `walk` seconds after flow j is done, as `run_after`. A builder's next job is ours to give, and the
    /// forecast that stopped every builder at its current job read the energy store 75-230 above the world's at 3:00-9:00
    /// (sim self68, the 30 s forecast against the store 30 s later), a Solar `short=0.0` with the store at 0 (f=7351)
    pub after: Vec<Option<(usize, f32)>>,
}

/// The builders of a plan and the jobs they take: the commander takes the first job in the order, and every builder that
/// comes free - the commander done with a job, or a constructor the plan's lab has just made - takes the next one not yet
/// taken whose energy will be there (`State::e_pays`), as the game passes one over that it can't pay. The lab makes a constructor while a job waits that no builder has taken; with none waiting, it makes the army.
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
    /// the planned builder's `Flow::rank` (its pool jobs take it; a constructor the lab makes takes `NEW`)
    pub rank: f32,
    /// seconds from the state when the lab turns to the army whatever job waits: when the first raid of theirs can stand
    /// at our home (`raid_first`), as a player makes the fighters that meet it before it comes. `None`: it never turns.
    /// Without it the crew made a constructor for every waiting job all the horizon (self27 f=1: `b44`, the extractor
    /// first on them) while the lab, once the plan's extractors stood to be raided, made Fleas (f=3705 `raid=7402`,
    /// `armck=7.141` < `armflea=15.603`); the same-map winners' plants made 1 constructor, then a Rover every ~5 s
    /// (Comet Catcher Remake 1.8, 18a2046b/ea25036b/57d1df6a: plant 69-81 s, constructor 91-106 s, Rovers from 84-110 s)
    pub army_from: Option<f32>,
    /// before any raid of theirs is forecast (none before our first plan: `their_first`), their lab is read from this
    /// plan's: their first fighter one build after our lab starts making, and its walk to our home - seconds after the
    /// lab's start
    pub army_after: Option<f32>,
}

/// A plan's jobs with the one its run took first (`Out::took`) in front, the others as they stood. A builder passes
/// over a job the energy can't pay for (`State::e_pays`), so an order and its run part: "factory, Solar" was played as
/// Solar, then factory, tied with the order that says so, and was carried out by its name, the factory on an empty store
/// (v1a243 f=452: both `got=10048`, the Solar done at 10 s and the factory at 29 s in both; energy 0-3 from 0:46 to
/// 2:25, lost at 7:03). Only the first: whether a later job can be paid is asked again when it comes up, of the store there
/// is then. Put wholly in the run's order, extractors went behind the energy the run guessed they would wait for (Salt Reef in
/// memory, seeds 1-4: 1,196 metal lost by 5:00 against 632, the most of 11 versions)
pub fn as_taken(order: &[usize], took: &[usize]) -> Vec<usize> {
    let first = took.first().copied().unwrap_or(0);
    order.get(first).copied().into_iter().chain(order.iter().enumerate().filter(|x| x.0 != first).map(|x| *x.1)).collect()
}

impl Crew {
    /// when the lab turns to the army, seconds from the state, the lab done at `lab_start` (`Out::done`: a finished lab's
    /// flow starts again at 0)
    pub fn turn(&self, lab_start: f32) -> f32 {
        self.army_from
            .unwrap_or(f32::INFINITY)
            .min(self.army_after.map_or(f32::INFINITY, |a| lab_start + a))
    }
    /// whether the lab makes a constructor at `t` with `taken` pool jobs taken
    fn makes_cv(&self, t: f32, taken: usize, lab_start: f32) -> bool {
        taken < self.pool.len() && self.unit_m > 0.0 && t < self.turn(lab_start)
    }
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
    /// whether more energy could have bought anything: the energy pace below full at some step (`e_short`), or metal
    /// short at a step where the converters ran below their capacity for want of energy (`conv_room`). `e_missing` counts
    /// the energy unspent at a metal shortage too
    pub e_short: bool,
    pub conv_room: bool,
    /// the second either of those first held: where more energy would first have bought something
    pub short_at: Option<f32>,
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
    /// how many of the crew's pool jobs a free builder looked at within the time, from the first on: those taken, and those
    /// passed over for want of energy. The run read nothing of a job past these but that one was waiting: another order that begins with the same jobs, and has one
    /// more waiting too, is the same run (econ.rs, the plan search's `eval`)
    pub taken: usize,
    /// the pool positions in the order builders took them (`as_taken`)
    pub took: Vec<usize>,
    /// stores at each whole second
    pub m_path: Vec<f32>,
    pub e_path: Vec<f32>,
    /// the stores' sizes at each whole second: a store full in the forecast is full at the size it had then, one Solar
    /// fewer done (vs113 f=2491: `e=1200 where it foresaw e=1100`, both full, read against today's 1200 as room and the
    /// winners' opening thrown away)
    pub m_cap: Vec<f32>,
    pub e_cap: Vec<f32>,
    /// `m_waste` and `e_waste` as they stood at each whole second: what a plan threw away while it had jobs, apart from
    /// what came in after its last one (econ.rs order search)
    pub m_lost: Vec<f32>,
    pub e_lost: Vec<f32>,
    /// at each whole second, what one more of each would have bought: energy/s the jobs and the upkeep wanted beyond
    /// what came, only while energy held them back more than metal did (`e_gap`); metal/s likewise (`m_gap`). Recorded
    /// only for a state that asks (`State::gaps`): the plan search's runs read none of them. The one count every price and
    /// shortage reads (econ.rs `Eco`): seven hand formulas each guessed it from today's flows and each got a case wrong
    /// (rs052, rs118, rs119, rs132; sim ord1: energy read short with metal at 0 and energy full; gate15 9:14: read not
    /// short with the energy store empty)
    pub e_gap: Vec<f32>,
    pub m_gap: Vec<f32>,
    /// metal/s the store threw away at each second (made with the store full)
    pub m_spill: Vec<f32>,
    /// energy/s at each second that nothing kept: thrown away for want of room, or turned by the converters into metal
    /// the store threw away. A converter runs only on the stock above its level, so any new draw takes this first
    /// (self45 20:00: 34 converters on 2170 e/s into a full metal store while the advanced lab read `eFree=32.4`)
    pub e_spill: Vec<f32>,
    /// energy/s at each second the converters turned into metal the store kept (`e_spill` holds the rest): burned only
    /// above their level, so a new draw takes it before the store falls (econ.rs `e_decide`). Uncounted, the
    /// Advanced Solar waited 29 short at 40 s on a forecast that never fell below the converters' level of 1,388 with
    /// the store full (sim es14 f=10861), and the metal piled to the cap by 7:00 (the spill stop gate)
    pub e_conv: Vec<f32>,
}

/// A builder of a crew run: the pool job it is busy with, the pool job it last stood at, whether a constructor
#[derive(Clone, Debug, PartialEq)]
struct Hand {
    job: Option<usize>,
    at: Option<usize>,
    con: bool,
}

/// A crew run as it stood at the top of the step in which a builder took a pool position: everything the run carries
/// from one step to the next (its paths apart, kept once in the `Rec`)
#[derive(Clone, Debug)]
pub struct Snap {
    s: State,
    hands: Vec<Hand>,
    read: Vec<bool>,
    toward: f32,
    out: Out,
    t: f32,
}

/// A crew run's record: for each pool position, the run at the top of the step that first looked at it (none for a position
/// not looked at within the time), and the stores at each second. An order that keeps the first `j` positions runs the same
/// until position `j` is looked at, so it goes on from `snaps[j]` instead of from the start (`State::resume_crew`): the
/// plan search's energy copies differ from the order they grow from only after the copy (econ.rs)
#[derive(Clone, Debug, Default)]
pub struct Rec {
    snaps: Vec<Option<std::rc::Rc<Snap>>>,
    m_path: Vec<f32>,
    e_path: Vec<f32>,
    m_cap: Vec<f32>,
    e_cap: Vec<f32>,
}

impl Rec {
    /// whether a run that keeps the first `j` positions of this one can go on from it
    pub fn has(&self, j: usize) -> bool {
        self.snaps.get(j).is_some_and(|x| x.is_some())
    }
}

/// One engine second is 30 frames; a second's step keeps the error under a frame's draw for anything we build (the
/// shortest job, a Solar by the commander, takes ~10 s).
pub const STEP: f32 = 1.0;
/// frames a game second (the engine's `GAME_SPEED`)
const FPS: f32 = 30.0;

/// What the jobs asking `high` and `low` of an input may take of the `avail` there is now: those on high all of it, those on
/// low what is left beyond `margin`, which the game holds back from them (`State::low_margin`). With none on low, all of it
fn may_take(avail: f32, high: f32, low: f32, margin: f32) -> f32 {
    if low <= 0.0 {
        return avail;
    }
    high.min(avail) + (avail - high - margin).max(0.0)
}

impl State {
    /// Play this state forward `secs` seconds, its planned jobs queued as its own `after` holds, and return the stores,
    /// when each flow was done, what each lab made and what was short or thrown away (`Out`)
    pub fn run(&self, secs: f32) -> Out {
        self.go(secs, &self.after, None)
    }

    /// Whether flow i is a job a walking builder goes to and from, which it will have another of: not a turret's or a
    /// lab's (they draw on by their own flows), nor one with no end. A state read back from the log says of no job whose
    /// it is (`who` 0): there only the walk tells
    fn walked(&self, i: usize) -> bool {
        let f = &self.flows[i];
        matches!(f.who, 0 | WHO_COM | WHO_CON) && f.left.is_finite() && f.then_m == 0.0 && f.then_e == 0.0
    }

    /// The job flow i follows (`after`)
    fn behind(&self, i: usize) -> Option<usize> {
        self.after.get(i).copied().flatten().map(|a| a.0)
    }

    /// This state with every walking builder carrying on once its planned jobs are done: jobs like those it has now, one
    /// after another with its own walks between, up to `secs`. Our builders never stop, but the plan ends, and the
    /// forecast held each one idle from there. Over the seconds of `next_done` (12 memory games: n16 seeds 0-5 and 7, n18
    /// seeds 0-4; `sim_check --span`, whose job each is read from the truth) the share of time metal ran short came
    /// within .25 of the truth in 45% of the states of 2:00-6:00, 38% of 6:00-12:00 and 53% of 12:00-20:00; carried on,
    /// 50%, 48% and 53%. Still too hopeful in 46%, 50% and 38%: the plants, the commander and the constructors all spend
    /// more than their flows say. Carrying on a builder whose last job has no plan behind it, at the others' mean walk,
    /// was no cure: 46%, 38% and 57%
    pub fn carry_on(&self, secs: f32) -> State {
        let mut st = self.clone();
        st.after.resize(st.flows.len(), None);
        let led: std::collections::BTreeSet<usize> = (0..st.flows.len()).filter_map(|i| st.behind(i)).collect();
        let ends: Vec<usize> = (0..st.flows.len()).filter(|&i| st.walked(i) && !led.contains(&i)).collect();
        for end in ends {
            let mut chain = vec![end];
            while let Some(p) = st.behind(chain[0]) {
                chain.insert(0, p);
            }
            let walks: Vec<f32> = chain.iter().filter_map(|&i| st.after[i].map(|a| a.1)).collect();
            let walk = if walks.is_empty() {
                st.flows[chain[0]].start
            } else {
                walks.iter().sum::<f32>() / walks.len() as f32
            };
            // (one at its last job with nothing planned: nothing says how far its next one is)
            if walk <= 0.0 {
                continue;
            }
            let (mut last, mut t) = (end, 0.0);
            // (a job counts at least a second, so a chain of finished ones ends)
            while t < secs {
                for &i in &chain {
                    let mut f = st.flows[i].clone();
                    f.start = 0.0;
                    t += (f.left + walk).max(1.0);
                    st.flows.push(f);
                    st.after.push(Some((last, walk)));
                    last = st.flows.len() - 1;
                }
            }
        }
        st
    }

    /// The seconds until a walking builder's job under way and its next one are done, meaned over the builders, each at
    /// most `most` (`out`: this state's run). None with no such builder. The mean, not the last to finish: the slowest
    /// builder's jobs stretched the span to minutes the forecast can't see
    pub fn next_done(&self, out: &Out, most: f32) -> Option<f32> {
        let led: std::collections::BTreeSet<usize> = (0..self.flows.len()).filter_map(|i| self.behind(i)).collect();
        let ends: Vec<f32> = (0..self.flows.len())
            .filter(|&i| self.walked(i))
            .filter(|&i| match self.behind(i) {
                Some(j) => self.behind(j).is_none(),
                None => !led.contains(&i) && self.flows[i].start > 0.0,
            })
            .map(|i| out.done.get(i).copied().unwrap_or(most).min(most))
            .collect();
        (!ends.is_empty()).then(|| ends.iter().sum::<f32>() / ends.len() as f32)
    }

    /// The share of the coming seconds in which metal is what holds our spending back, and those seconds: the average
    /// builder's job under way and its next one (`next_done`), at least `now` where nobody walks, the builders carrying
    /// on (`carry_on`). `out` is this state's own run
    pub fn metal_short(&self, out: &Out, now: f32, most: f32) -> (f32, f32) {
        let secs = self.next_done(out, most).unwrap_or(now).max(1.0).ceil();
        let gap = self.carry_on(secs).run(secs).m_gap;
        let last = gap.last().copied().unwrap_or(0.0);
        let short = (0..secs as usize).filter(|&i| gap.get(i).copied().unwrap_or(last) > 0.0).count();
        (short as f32 / secs, secs)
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

    /// `run_crew`, its record kept (`Rec`)
    pub fn run_crew_rec(&self, secs: f32, crew: &Crew) -> (Out, Rec) {
        let (s, hands, out) = self.init(&[], Some(crew));
        let mut rec = Rec { snaps: vec![None; crew.pool.len()], ..Default::default() };
        let out = Self::turn(s, hands, Vec::new(), 0.0, out, 0.0, secs, &[], Some(crew), Some(&mut rec));
        rec.m_path = out.m_path.clone();
        rec.e_path = out.e_path.clone();
        rec.m_cap = out.m_cap.clone();
        rec.e_cap = out.e_cap.clone();
        (out, rec)
    }

    /// `run_crew` of this state (its flows the new order's) going on from `rec`, a run of an order whose first `j` pool
    /// positions are this one's, from the step that first looked at position `j`: the same `Out` a run from the start gives, the
    /// steps before it not played again. `k0` is the first pool flow. Kept as a record too when `keep`.
    pub fn resume_crew(&self, rec: &Rec, k0: usize, j: usize, secs: f32, crew: &Crew, keep: bool) -> (Out, Option<Rec>) {
        let Some(snap) = rec.snaps.get(j).and_then(|x| x.clone()) else {
            return if keep {
                let (o, r) = self.run_crew_rec(secs, crew);
                (o, Some(r))
            } else {
                (self.run_crew(secs, crew), None)
            };
        };
        let mut s = snap.s.clone();
        let cut = (k0 + j).min(s.flows.len());
        s.flows.truncate(cut);
        s.flows.extend(self.flows[cut.min(self.flows.len())..].iter().cloned().map(|mut f| {
            f.start = f32::INFINITY;
            f
        }));
        let n = s.flows.len();
        let mut out = snap.out.clone();
        out.done.truncate(cut);
        out.done.resize(n, f32::INFINITY);
        out.made.truncate(cut);
        out.made.resize(n, 0.0);
        out.stood.truncate(cut);
        out.stood.resize(n, 0.0);
        let steps = ((snap.t / STEP).round() as usize).min(rec.m_path.len());
        out.m_path = rec.m_path[..steps].to_vec();
        out.e_path = rec.e_path[..steps].to_vec();
        out.m_cap = rec.m_cap[..steps.min(rec.m_cap.len())].to_vec();
        out.e_cap = rec.e_cap[..steps.min(rec.e_cap.len())].to_vec();
        let mut new = keep.then(|| {
            let mut snaps = vec![None; crew.pool.len()];
            for (x, v) in rec.snaps.iter().take(j).enumerate() {
                if x < snaps.len() {
                    snaps[x] = v.clone();
                }
            }
            Rec { snaps, ..Default::default() }
        });
        let out = Self::turn(s, snap.hands.clone(), snap.read.clone(), snap.toward, out, snap.t, secs, &[], Some(crew), new.as_mut());
        if let Some(r) = new.as_mut() {
            r.m_path = out.m_path.clone();
            r.e_path = out.e_path.clone();
            r.m_cap = out.m_cap.clone();
            r.e_cap = out.e_cap.clone();
        }
        (out, new)
    }

    /// The run every entry but the resumed ones share: set the state up for `after` and `crew` (`init`) and step it from
    /// second 0 to `secs` (`turn`), no record kept
    fn go(&self, secs: f32, after: &[Option<(usize, f32)>], crew: Option<&Crew>) -> Out {
        let (s, hands, out) = self.init(after, crew);
        Self::turn(s, hands, Vec::new(), 0.0, out, 0.0, secs, after, crew, None)
    }

    /// A run's start: a copy of the state whose crew pool jobs and queued (`after`) jobs wait unstarted (start infinite)
    /// until a builder takes them or the job before is done, one free builder (the commander), and an `Out` with no flow
    /// done and nothing made
    fn init(&self, after: &[Option<(usize, f32)>], crew: Option<&Crew>) -> (State, Vec<Hand>, Out) {
        let mut s = self.clone();
        let hands = vec![Hand {
            job: None,
            at: None,
            con: false,
        }];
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
        let out = Out {
            done: vec![f32::INFINITY; s.flows.len()],
            made: vec![0.0; s.flows.len()],
            stood: vec![0.0; s.flows.len()],
            ..Default::default()
        };
        (s, hands, out)
    }

    /// The model's loop: from second `t` to `secs`, a step a second. Each step free builders take the next pool jobs (with
    /// their walk; a constructor at its power and speed), the running flows draw in the engine's rounds of whole steps,
    /// oldest builder first, the upkeep cut with them; finished jobs add their income, storage and metal back, a finished
    /// lab starts producing, and the lab's spend becomes constructors while a pool job waits (army after); converters run
    /// on the stock above their level and what the stores can't hold is lost. Steps that repeat themselves are added at
    /// once up to the next event. `rec`, when given, keeps the run at each pool position for `resume_crew`. Returns the
    /// `Out` with its per-second paths
    #[allow(clippy::too_many_arguments)]
    fn turn(
        mut s: State,
        mut hands: Vec<Hand>,
        mut read: Vec<bool>,
        mut toward: f32,
        mut out: Out,
        mut t: f32,
        secs: f32,
        after: &[Option<(usize, f32)>],
        crew: Option<&Crew>,
        mut rec: Option<&mut Rec>,
    ) -> Out {
        // the step's running flows and labs' spend, kept for the run (allocated each step, they were a share of every run)
        let mut live: Vec<usize> = Vec::with_capacity(s.flows.len());
        // how many of them are on high: first in the list, those on low behind them (`Flow::low`)
        let mut high = 0usize;
        let mut lab_spent: Vec<(usize, f32)> = Vec::new();
        let mut paces: Vec<f32> = Vec::with_capacity(s.flows.len());
        let mut sel: Vec<usize> = Vec::with_capacity(s.flows.len());
        // the running set changes only when a flow starts (its start passed, or set by a builder or `after`) or finishes:
        // found again then, not by every flow at every step
        let mut rebuild = true;
        let mut next_start = f32::INFINITY;
        // `read`: the pool positions a free builder has looked at, from the first on, each true once taken
        let mut taken = read.iter().filter(|&&x| x).count();
        // of the metal and energy in store, what a shortage of the other told already would have spent (`e_gap`, `m_gap`)
        let mut claimed = (0.0f32, 0.0f32);
        while t < secs {
            let dt = STEP.min(secs - t);
            lab_spent.clear();
            // what this step changes, to tell a step that will repeat itself to the horizon (`steady` below)
            let (m0, e0, taken0, hands0, toward0) = (s.m, s.e, taken, hands.len(), toward);
            let (mm0, em0, ms0, mw0, ew0) = (out.m_missing, out.e_missing, out.m_spent, out.m_waste, out.e_waste);
            let mut moved = false;
            if let Some(c) = crew {
                // the run as it stands before a builder looks at a further position: what an order sharing the positions
                // before it goes on from. What the step changes until then is the flows taken in it, put back in the copy
                let read0 = read.clone();
                let mut before: Vec<(usize, Flow)> = Vec::new();
                let mut took: Vec<usize> = Vec::new();
                for k in 0..hands.len() {
                    if taken >= c.pool.len() {
                        break;
                    }
                    if hands[k].job.is_some() {
                        continue;
                    }
                    let (at, con) = (hands[k].at, hands[k].con);
                    // The next job whose energy will be there: the game refuses the others (econ.rs `e_decide`) and its
                    // builder takes the next one it can pay. Begun on an empty store, the Vehicle Plant first promised an
                    // extractor at 63 s that the game refused at 0:37 and 0:48, and beat the extractor first by 1.8% on it
                    // (v1a182 f=2; true: 78-352 s or never in the seven Cortex games on Hooked, v1a173, 176, 179-182).
                    // None of them payable, the builder waits for the energy
                    // - and while one waits for its energy, no later job takes that energy from it: only one that costs none or
                    //   makes some goes before it. v1a245 f=422, 708 of the plant's 1,550 energy in store: wherever the order had
                    //   the plant it was done at 81 s, the radar before it at 4 s on the energy it waited for, and all orders were
                    //   worth the same within 2%; a radar, a floating radar and a Tidal went up first, the plant at 1:47
                    let mut pick = None;
                    let mut saving = false;
                    for x in 0..c.pool.len() {
                        if x == read.len() {
                            read.push(false);
                        }
                        if read[x] || saving && s.flows[c.pool[x]].takes_energy() {
                            continue;
                        }
                        let w = match at {
                            None => c.first_walk.get(x).copied().unwrap_or(0.0),
                            Some(a) => c.walk.get(a).and_then(|r| r.get(x)).copied().unwrap_or(0.0),
                        };
                        let (walk, power) = if con { (w * c.slow, c.power) } else { (w, 1.0) };
                        if s.e_pays(c.pool[x], t, walk, power) {
                            pick = Some((x, walk));
                            break;
                        }
                        saving = true;
                    }
                    // (another free builder walks at another speed, or builds at another power: it looks for itself)
                    let Some((x, walk)) = pick else { continue };
                    let i = c.pool[x];
                    if rec.is_some() {
                        before.push((i, s.flows[i].clone()));
                    }
                    let f = &mut s.flows[i];
                    f.rank = if con { NEW } else { c.rank };
                    if con {
                        f.m *= c.power;
                        f.e *= c.power;
                        f.left /= c.power.max(f32::EPSILON);
                    }
                    f.start = t + walk;
                    hands[k].job = Some(x);
                    read[x] = true;
                    took.push(x);
                    taken += 1;
                }
                if let Some(r) = rec.as_deref_mut().filter(|_| read.len() > read0.len()) {
                    let m_path = std::mem::take(&mut out.m_path);
                    let e_path = std::mem::take(&mut out.e_path);
                    let m_cap = std::mem::take(&mut out.m_cap);
                    let e_cap = std::mem::take(&mut out.e_cap);
                    let mut s0 = s.clone();
                    let mut hands0 = hands.clone();
                    for (i, f) in before {
                        s0.flows[i] = f;
                        for h in hands0.iter_mut().filter(|h| h.job.is_some_and(|x| c.pool[x] == i)) {
                            h.job = None;
                        }
                    }
                    let from = read0.len();
                    let snap = std::rc::Rc::new(Snap { s: s0, hands: hands0, read: read0, toward, out: out.clone(), t });
                    out.m_path = m_path;
                    out.e_path = e_path;
                    out.m_cap = m_cap;
                    out.e_cap = e_cap;
                    for x in from..read.len().min(r.snaps.len()) {
                        r.snaps[x] = Some(snap.clone());
                    }
                }
                // (after the snapshot, which goes on from before this step's jobs are taken)
                out.took.extend(took);
            }
            // what the flows running now want
            if rebuild || taken != taken0 || t >= next_start {
                live.clear();
                live.extend((0..s.flows.len()).filter(|&i| s.flows[i].start <= t && s.flows[i].left > 0.0));
                next_start = s
                    .flows
                    .iter()
                    .filter(|f| f.left > 0.0 && f.start > t)
                    .map(|f| f.start)
                    .fold(f32::INFINITY, f32::min);
                // in age order, for the shortage's rounds below: put in order when the set changes, not at every step
                // (v1a42's tape, f=1: 131 runs of the opening search 18 ms, a 41 ms frame; a job's rank is set as it is taken)
                // those on low after them all, the smallest draw first: the game asks every few frames whether a low one's
                // draw fits, so a small one steps out of each little that comes in, and a large one waits until it has built up
                live.sort_by(|&a, &b| {
                    let (x, y) = (&s.flows[a], &s.flows[b]);
                    x.low.cmp(&y.low).then(if x.low { x.m.total_cmp(&y.m).then(x.e.total_cmp(&y.e)) } else { x.rank.total_cmp(&y.rank) }).then(a.cmp(&b))
                });
                high = live.iter().take_while(|&&i| !s.flows[i].low).count();
                rebuild = false;
            }
            let (wm, we) = live.iter().fold((0.0, 0.0), |a, &i| {
                (a.0 + s.flows[i].m * dt, a.1 + s.flows[i].e * dt)
            });
            // the upkeep asks beside the builders, not before them: a shortage cuts both by the share stock and income
            // cover, and an extractor whose upkeep goes unpaid makes no metal
            let e_avail0 = s.e + s.e_make * dt;
            let up_want = s.e_upkeep * dt;
            // what those on high ask, for which the game holds everything back before one on low builds
            let (wm_h, we_h) = if high == live.len() {
                (wm, we)
            } else {
                live[..high].iter().fold((0.0, 0.0), |a, &i| (a.0 + s.flows[i].m * dt, a.1 + s.flows[i].e * dt))
            };
            let pace_e = if we + up_want > 0.0 {
                // energy income below nothing (a plan's buildings drawing more than the team makes, the store empty)
                // stops every job and the upkeep, never runs them backward: read as a share, it was below 0 and the jobs
                // gave their metal back (gate14 f=1: `make=-1`, pace -0.012, a job at 6 s left grew each second)
                (e_avail0 / (we + up_want)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            // the upkeep is cut by the shortage of those on high alone: one on low stands still before it takes from it
            let pace_up = if high == live.len() {
                pace_e
            } else if we_h + up_want > 0.0 {
                (e_avail0 / (we_h + up_want)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let up = up_want * pace_up;
            let e_avail = e_avail0 - up;
            // the reclaims running now bring their metal beside what stands makes (`Flow::makes_m`)
            let rec_m: f32 = live.iter().map(|&i| s.flows[i].makes_m).sum();
            let m_avail = s.m + (s.m_make + rec_m - s.m_upkept * (1.0 - pace_up)) * dt;
            let pace_m = if wm > 0.0 {
                (m_avail / wm).clamp(0.0, 1.0)
            } else {
                1.0
            };
            // each running job a whole step or none every frame, oldest builder first, while what is held covers both of
            // its inputs (`CUnit::AddBuildPower`), and the income comes in at its makers' slow updates, a lump each half
            // second (`CUnit::SlowUpdate`): out of a lump every builder that can pay steps, frame after frame, until it
            // cannot, so a shortage is shared in rounds and only the rest of a round goes by age. Read as one smooth
            // income to the oldest first, the commander's extractor took all 30 energy a second and the Vehicle Plant
            // none (v1a42 0:25: 224 metal forecast 30 s on, 429 in the game; the game paid the commander 18% of its
            // steps and the plant 19%, the extractor done in 33 s where the forecast had 17). The rounds are counted, not
            // played: as many as what is held covers for all that step, then again for those that still can
            paces.clear();
            paces.resize(s.flows.len(), 0.0);
            let frames = dt * FPS;
            let (inc_m, inc_e) = (m_avail - s.m, e_avail - s.e);
            let (mut m_left, mut e_left) = (s.m.max(0.0), s.e.max(0.0));
            let mut played = 0.0f32;
            // nothing short: what is held pays every job the whole step, and no round is counted (most steps of most
            // plans; counted every step, a late search's runs cost 0.63 ms each: gate, v1a04 34:00, `plans.sim=48/76`,
            // a 57 ms frame)
            let (all_m, all_e): (f32, f32) = (wm_h / dt.max(f32::EPSILON), we_h / dt.max(f32::EPSILON));
            if all_m * dt <= m_left + inc_m.min(0.0) && all_e * dt <= e_left + inc_e.min(0.0) {
                for &i in &live[..high] {
                    paces[i] = 1.0;
                }
                m_left = (m_left + inc_m - all_m * dt).max(0.0);
                e_left = (e_left + inc_e - all_e * dt).max(0.0);
                played = frames;
            }
            // a step's half-second lumps are alike while the store stays empty, so its rounds are counted once out of
            // the step's whole lump (counted per lump, `sim_check` 30 s ahead read the same: metal |err| 108/88/202/84
            // against 108/89/201/84 on v1a42/41/37/35, at twice the passes; gate, v1a04 13:00, 354 runs in one search)
            while played < frames {
                let cyc = frames - played;
                played += cyc;
                m_left = (m_left + inc_m * cyc / frames).max(0.0);
                e_left = (e_left + inc_e * cyc / frames).max(0.0);
                let mut room = cyc;
                while room > 0.0 {
                    // those that step this frame, in age order, and what one round of them draws: found once a round
                    // and kept (found again to pay it, a late search's runs cost twice the passes: gate, v1a04 26:00,
                    // `plans.sim=32/178`)
                    let (mut rm, mut re) = (0.0f32, 0.0f32);
                    sel.clear();
                    for &i in &live[..high] {
                        let f = &s.flows[i];
                        let (nm, ne) = (f.m / FPS, f.e / FPS);
                        if m_left - rm >= nm && e_left - re >= ne {
                            rm += nm;
                            re += ne;
                            sel.push(i);
                        }
                    }
                    if sel.is_empty() {
                        break;
                    }
                    // whole rounds; but when every running job steps in the round, what is left under one round is
                    // carried into the next lump and shared there the same way, so the last round counts by its part:
                    // the short store ends at nothing, and a step that repeats itself is seen to (`steady` below; left
                    // as a remainder that differed step by step, no step repeated and every second of 1,641 was
                    // stepped: v1a42's tape, f=1, 131 runs 18 ms against 91 in 6 ms before the rounds, a 41 ms frame)
                    let all = sel.len() == high;
                    let whole = |x: f32| if all { x } else { x.floor().max(1.0) };
                    let k = (if rm > 0.0 { whole(m_left / rm) } else { room })
                        .min(if re > 0.0 { whole(e_left / re) } else { room })
                        .min(room);
                    if k <= 0.0 {
                        break;
                    }
                    for &i in &sel {
                        paces[i] += k / frames;
                    }
                    m_left = (m_left - rm * k).max(0.0);
                    e_left = (e_left - re * k).max(0.0);
                    room -= k;
                }
            }
            // then those on low, out of what the full draw of those on high and the game's margin leave (`low_margin`)
            let margin = if high < live.len() { s.low_margin() } else { (0.0, 0.0) };
            if high < live.len() {
                let mut bm = (m_avail - wm_h - margin.0).min(m_left);
                let mut be = (e_avail - we_h - margin.1).min(e_left);
                for &i in &live[high..] {
                    let (nm, ne) = (s.flows[i].m * dt, s.flows[i].e * dt);
                    let of = |b: f32, n: f32| if n > 0.0 { (b / n).clamp(0.0, 1.0) } else { 1.0 };
                    let p = of(bm, nm).min(of(be, ne));
                    paces[i] = p;
                    (bm, be) = (bm - nm * p, be - ne * p);
                    (m_left, e_left) = ((m_left - nm * p).max(0.0), (e_left - ne * p).max(0.0));
                }
            }
            // which input holds the jobs back: energy only where its pace is below what metal alone would allow (the
            // upkeep paid, so the extractors make their metal). Energy short with metal shorter buys nothing: read as
            // short at any pace below 1, the plans copied energy jobs while metal sat at 0 and energy full (sim ord1
            // 2:30-6:30)
            // - of what the jobs may take, which for those on low leaves out what the game holds back from them (`may_take`):
            // counted as there for them, a store kept at that rest covered every draw while they stood still for it. v1a216
            // 3:00-8:00: our metal store under 60 in 57% of the looks with the energy store full, our jobs asking 30 metal a
            // second of 13.5, and 66 of the 92 builders' picks made then read no second of metal short
            let share = |has: f32, want: f32| if want > 0.0 { (has / want).clamp(0.0, 1.0) } else { 1.0 };
            let has_e = may_take(e_avail0, we_h + up_want, we - we_h, margin.1);
            let has_m = may_take(m_avail, wm_h, wm - wm_h, margin.0);
            let gap_pace_e = share(has_e, we + up_want);
            // - and the same metal waits for energy once: what the seconds before would have spent of the store with the
            // energy there (`claimed`) is not there again for this one, and energy waiting for metal likewise. Counted anew
            // every second, 280 metal in store on 6 a second kept two plants and nine builders `short=217` energy a second
            // for the whole horizon, at 110 made and the store full (v1a215 T0, 3:42: two Solars in 4 s)
            let pace_m_full = share(may_take(s.m - claimed.0 + (s.m_make + rec_m) * dt, wm_h, wm - wm_h, margin.0), wm);
            let pace_e_full = share(may_take(e_avail0 - claimed.1, we_h + up_want, we - we_h, margin.1), we + up_want);
            let pace_m_now = share(has_m, wm);
            let e_binds = gap_pace_e < pace_m_full;
            let e_gap = if e_binds {
                (pace_m_full * we + up_want - has_e).max(0.0) / dt.max(f32::EPSILON)
            } else {
                0.0
            };
            let m_gap = if pace_m_now < pace_e_full {
                (pace_e_full * wm - has_m).max(0.0) / dt.max(f32::EPSILON)
            } else {
                0.0
            };
            out.e_short |= e_binds;
            if e_binds && out.short_at.is_none() {
                out.short_at = Some(t);
            }
            // what was missing is what the binding input lacked: the other one waits on it and is not missing
            out.m_missing += m_gap * dt / secs.max(f32::EPSILON);
            out.e_missing += e_gap * dt / secs.max(f32::EPSILON);
            let mut m = m_left;
            let mut e = e_left;
            out.m_spent += m_avail.max(0.0) - m_left;
            for &i in &live {
                let f = &mut s.flows[i];
                if f.left.is_infinite() {
                    let spent = f.m * dt * paces[i];
                    lab_spent.push((i, spent));
                    // what the lab makes stands from the middle of the step on, a constructor as a fighter: both are its
                    // metal kept as a unit. Counted for fighters alone, every constructor the crew made was metal lost, and
                    // the plans that put the lab first (whose jobs wait for its constructors) read lowest (rs172 f=510-1920:
                    // `lab@2384,1408:got=5687[lab0 b1]` against 6150 for the lab fourth, b0; the lab went up at 2:13)
                    out.stood[i] +=
                        spent * (1.0 - (t + dt / 2.0) / secs.max(f32::EPSILON)).max(0.0);
                    match crew.filter(|c| {
                        c.lab.and_then(|l| c.pool.get(l)) == Some(&i) && c.makes_cv(t, taken, out.done[i])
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
                // a reclaim costs nothing and so is never short: it runs the whole step
                if f.makes_m > 0.0 {
                    paces[i] = 1.0;
                }
                f.left -= dt * paces[i];
                if f.left <= 0.0 && before > 0.0 {
                    moved = true;
                    // done inside the step: at the part of it the remaining work took
                    out.done[i] = t + dt * (before / (dt * paces[i]).max(f32::EPSILON)).min(1.0);
                    s.m_make += f.gives_m;
                    s.conv_e += f.conv_e;
                    m += f.back_m;
                    // a negative yield is upkeep (`energy_rate`: make less upkeep), asked beside the builders and cut with
                    // them, and the metal of a building that pays it is made only while it is paid (`CUnit::SlowUpdate`), as
                    // for what stands (`eco_read`: e_upkeep, m_upkept). Added to the income, a planned extractor made its
                    // metal with the store at 0: gate16 f=391, the lab-first plan's energy empty from 30 s to its end
                    // (`[PROBE-EPATH] 978,503,185,0,0...`) and every Solar first scored lower (`got=435890` against 473448)
                    if f.gives_e < 0.0 {
                        s.e_upkeep -= f.gives_e;
                        s.m_upkept += f.gives_m;
                    } else {
                        s.e_make += f.gives_e;
                    }
                    s.m_sto += f.sto_m;
                    s.e_sto += f.sto_e;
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
                            // a lab that stands now was made now
                            rank: NEW,
                            ..Default::default()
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
            // a flow following another starts when that one is done: only a step that finished one can start it
            let finished = moved;
            for (f, a) in s.flows.iter_mut().zip(after).filter(|_| finished) {
                if let Some((j, walk)) = *a {
                    if f.start.is_infinite() && out.done.get(j).is_some_and(|d| d.is_finite()) {
                        moved = true;
                        f.start = out.done[j] + walk;
                    }
                }
            }
            // converters on what is left in stock
            let conv = (s.conv_e * dt).min((e - s.conv_level * s.e_sto).max(0.0));
            out.conv_room |= pace_m < 1.0 && conv < s.conv_e * dt;
            if pace_m < 1.0 && conv < s.conv_e * dt && out.short_at.is_none() {
                out.short_at = Some(t);
            }
            e -= conv;
            m += conv * s.conv_m_per_e;
            out.m_waste += (m - s.m_sto).max(0.0);
            out.e_waste += (e - s.e_sto).max(0.0);
            let spill = (m - s.m_sto).max(0.0) / dt.max(f32::EPSILON);
            let conv_thrown = if s.conv_m_per_e > 0.0 { conv.min((m - s.m_sto).max(0.0) / s.conv_m_per_e) } else { 0.0 };
            let e_spill = ((e - s.e_sto).max(0.0) + conv_thrown) / dt.max(f32::EPSILON);
            let e_conv = (conv - conv_thrown).max(0.0) / dt.max(f32::EPSILON);
            s.m = m.clamp(0.0, s.m_sto);
            s.e = e.clamp(0.0, s.e_sto);
            let was = claimed;
            claimed.0 = (claimed.0 + (pace_m_full - gap_pace_e) * wm).clamp(0.0, s.m);
            claimed.1 = (claimed.1 + (pace_e_full - pace_m_now) * we).clamp(0.0, s.e);
            // the next second claims the same: nothing more was claimed, or what is left unclaimed stayed as it was
            let free = (s.m - claimed.0, s.e - claimed.1);
            let settled = (claimed.0 == was.0 || (free.0 - (m0 - was.0)).abs() < 1e-3) && (claimed.1 == was.1 || (free.1 - (e0 - was.1)).abs() < 1e-3);
            rebuild |= moved;
            t += dt;
            out.m_path.push(s.m);
            out.e_path.push(s.e);
            out.m_cap.push(s.m_sto);
            out.e_cap.push(s.e_sto);
            out.m_lost.push(out.m_waste);
            out.e_lost.push(out.e_waste);
            if s.gaps {
                out.e_gap.push(e_gap);
                out.m_gap.push(m_gap);
                out.m_spill.push(spill);
                out.e_spill.push(e_spill);
                out.e_conv.push(e_conv);
            }
            // a steady step: the stores where they were, no builder taken on or made, and either nothing moving at all (a
            // stall with nothing coming in: pace 0, every job stands as it is) or no job left to start, run or finish.
            // Every step after it is the same one, so the whole steps to the horizon are added at once; stepped one by
            // one, most of a plan's 1,641 seconds repeated the step before (gate14 f=1: 152 runs, 44 of the frame's 66 ms;
            // of them 92 stood still with their energy income at 0 or below, 11 of 81 jobs taken)
            let steady = dt == STEP
                && settled
                && !moved
                && taken == taken0
                && hands.len() == hands0
                && toward == toward0
                && s.m == m0
                && s.e == e0
                && (live.iter().all(|&i| paces[i] <= 0.0) || crew.is_none_or(|c| taken >= c.pool.len()) && s.flows.iter().enumerate().all(|(i, f)| {
                    // done, a lab running, or a job never to start: none in the crew's pool is left, and one that follows
                    // another (`after`) waits on a job that has not started (not done, so not running, as checked here)
                    f.left <= 0.0
                        || (f.left.is_infinite() && f.start <= t)
                        || (f.start.is_infinite()
                            && after.get(i).copied().flatten().is_none_or(|(j, _)| {
                                !out.done.get(j).is_some_and(|d| d.is_finite())
                                    && s.flows.get(j).is_none_or(|g| g.start.is_infinite())
                            }))
                }));
            // and only to the next job's start: a step with nothing running moves nothing, but a job a builder walks to
            // starts later. Jumped to the horizon, every plan whose first job lay a walk away stood still with both stores
            // full and finished nothing (gate16 f=1: `mex@1256,3704:got=0[e+0 lab1 b0 made=0 x=0 -,-,-...]`, 2.7 s
            // away; the extractor first never weighed, the lab first won)
            let n = ((secs - t) / STEP).floor().min(((next_start - t) / STEP).floor() - 1.0);
            if steady && n >= 1.0 {
                out.m_missing += (out.m_missing - mm0) * n;
                out.e_missing += (out.e_missing - em0) * n;
                out.m_spent += (out.m_spent - ms0) * n;
                let (mw1, ew1, dmw, dew) = (out.m_waste, out.e_waste, out.m_waste - mw0, out.e_waste - ew0);
                out.m_lost.extend((1..=n as usize).map(|j| mw1 + dmw * j as f32));
                out.e_lost.extend((1..=n as usize).map(|j| ew1 + dew * j as f32));
                out.m_waste += (out.m_waste - mw0) * n;
                out.e_waste += (out.e_waste - ew0) * n;
                // what stands of a lab's metal falls with the time left: the sum over the steps at t, t+1, ... t+n-1
                // of (1 - (t_k + 1/2) / secs)
                let share = n - (n * (t + STEP / 2.0) + n * (n - 1.0) / 2.0 * STEP) / secs.max(f32::EPSILON);
                for &(i, spent) in &lab_spent {
                    out.stood[i] += spent * share;
                    out.made[i] += if crew.is_some_and(|c| c.lab.and_then(|l| c.pool.get(l)) == Some(&i) && c.makes_cv(t, taken, out.done[i])) { 0.0 } else { spent * n };
                }
                out.m_path.extend(std::iter::repeat_n(s.m, n as usize));
                out.e_path.extend(std::iter::repeat_n(s.e, n as usize));
                out.m_cap.extend(std::iter::repeat_n(s.m_sto, n as usize));
                out.e_cap.extend(std::iter::repeat_n(s.e_sto, n as usize));
                if s.gaps {
                    out.e_gap.extend(std::iter::repeat_n(e_gap, n as usize));
                    out.m_gap.extend(std::iter::repeat_n(m_gap, n as usize));
                    out.m_spill.extend(std::iter::repeat_n(spill, n as usize));
                    out.e_spill.extend(std::iter::repeat_n(e_spill, n as usize));
                    out.e_conv.extend(std::iter::repeat_n(e_conv, n as usize));
                }
                t += STEP * n;
            } else if let Some(ks) = (settled && dt == STEP
                && !moved
                && taken == taken0
                && hands.len() == hands0
                && crew.is_none_or(|c| taken >= c.pool.len() || hands.iter().all(|h| h.job.is_some())))
            .then(|| {
                // a store moving by the same amount each step repeats the step too, while nothing it decides on changes:
                // a store that moves is one whose input covered every job and the upkeep (its slack, so every pace stays
                // 1), until falling it no longer covers them or crosses the converters' level, or rising it reaches its
                // cap or that level. Stepped one by one while the stores moved, one late plan search was 201,923 steps in
                // 236 runs (gate14 replayed, f=33662: 47 ms, `plans.sim=23`)
                let (dm, de) = (s.m - m0, s.e - e0);
                let mut b = f32::INFINITY;
                if dm != 0.0 {
                    let slack = m_avail - wm - margin.0;
                    if slack < 0.0 || m > s.m_sto {
                        return None;
                    }
                    b = b.min(if dm < 0.0 { slack / -dm } else { (s.m_sto - s.m) / dm });
                }
                if de != 0.0 {
                    let slack = e_avail0 - (we + up_want) - margin.1;
                    let (c, lvl) = (s.conv_e * dt, s.conv_level * s.e_sto);
                    let full = c > 0.0 && conv >= c;
                    if slack < 0.0 || e > s.e_sto || (c > 0.0 && conv > 0.0 && !full) {
                        return None;
                    }
                    if de < 0.0 {
                        b = b.min(slack / -de);
                        if full {
                            b = b.min((e_left - lvl - c) / -de);
                        }
                    } else {
                        b = b.min((s.e_sto - s.e) / de);
                        if c > 0.0 && !full {
                            b = b.min((lvl - e_left) / de);
                        }
                    }
                }
                Some((b, dm, de))
            })
            .flatten()
            {
                let (ks, dm, de) = ks;
                // the stores where they were while jobs still run: every step to the next event (a flow starting, a job
                // done, a constructor made) is this one again, so those steps are added at once, the event's step played
                // as before. Stepped one by one, half a late plan's steps repeated the one before (gate14 replayed,
                // f=30166: 103,407 of 210,917 steps in 143 runs, `plans.sim=12` of a 34 ms frame)
                let mut k = n.min(((next_start - t) / STEP).floor() - 1.0).min(ks.floor() - 1.0);
                let lab_c = crew.and_then(|c| c.lab.and_then(|l| c.pool.get(l)).copied().filter(|&i| c.makes_cv(t, taken, out.done[i])).map(|i| (i, c.unit_m)));
                // and not past the lab's turn to the army
                if let Some(a) = crew
                    .and_then(|c| c.lab.and_then(|l| c.pool.get(l)).map(|&i| c.turn(out.done[i])))
                    .filter(|&a| a > t && a.is_finite())
                {
                    k = k.min(((a - t) / STEP).floor() - 1.0);
                }
                for &i in &live {
                    let f = &s.flows[i];
                    if f.left.is_finite() && paces[i] > 0.0 {
                        k = k.min((f.left / (STEP * paces[i])).floor() - 1.0);
                    }
                }
                let lab_step = lab_c.and_then(|(i, _)| lab_spent.iter().find(|x| x.0 == i)).map_or(0.0, |x| x.1);
                if let Some((_, unit)) = lab_c.filter(|_| lab_step > 0.0) {
                    k = k.min(((unit - toward) / lab_step).floor() - 1.0);
                }
                if k >= 1.0 {
                    out.m_missing += (out.m_missing - mm0) * k;
                    out.e_missing += (out.e_missing - em0) * k;
                    out.m_spent += (out.m_spent - ms0) * k;
                    let (mw1, ew1, dmw, dew) = (out.m_waste, out.e_waste, out.m_waste - mw0, out.e_waste - ew0);
                    out.m_lost.extend((1..=k as usize).map(|j| mw1 + dmw * j as f32));
                    out.e_lost.extend((1..=k as usize).map(|j| ew1 + dew * j as f32));
                    out.m_waste += (out.m_waste - mw0) * k;
                    out.e_waste += (out.e_waste - ew0) * k;
                    let share = k - (k * (t + STEP / 2.0) + k * (k - 1.0) / 2.0 * STEP) / secs.max(f32::EPSILON);
                    for &(i, spent) in &lab_spent {
                        out.stood[i] += spent * share;
                        if lab_c.is_some_and(|c| c.0 == i) {
                            toward += spent * k;
                        } else {
                            out.made[i] += spent * k;
                        }
                    }
                    for &i in &live {
                        let f = &mut s.flows[i];
                        if f.left.is_finite() {
                            f.left -= STEP * paces[i] * k;
                        }
                    }
                    let (m1, e1) = (s.m, s.e);
                    out.m_path.extend((1..=k as usize).map(|j| m1 + dm * j as f32));
                    out.e_path.extend((1..=k as usize).map(|j| e1 + de * j as f32));
                    out.m_cap.extend(std::iter::repeat_n(s.m_sto, k as usize));
                    out.e_cap.extend(std::iter::repeat_n(s.e_sto, k as usize));
                    s.m = (m1 + dm * k).clamp(0.0, s.m_sto);
                    s.e = (e1 + de * k).clamp(0.0, s.e_sto);
                    claimed.0 = if claimed.0 == was.0 { claimed.0.min(s.m) } else { (s.m - free.0).max(0.0) };
                    claimed.1 = if claimed.1 == was.1 { claimed.1.min(s.e) } else { (s.e - free.1).max(0.0) };
                    if s.gaps {
                        out.e_gap.extend(std::iter::repeat_n(e_gap, k as usize));
                        out.m_gap.extend(std::iter::repeat_n(m_gap, k as usize));
                        out.m_spill.extend(std::iter::repeat_n(spill, k as usize));
                    out.e_spill.extend(std::iter::repeat_n(e_spill, k as usize));
                    out.e_conv.extend(std::iter::repeat_n(e_conv, k as usize));
                    }
                    t += STEP * k;
                }
            }
        }
        out.m = s.m;
        out.e = s.e;
        // (a job passed over was looked at too: the run depends on it)
        out.taken = read.len();
        out
    }

    /// Whether the energy for flow `i`, taken now (`t`) by a builder `walk` seconds away with `power` times the flow's
    /// build power, will be there by the time it is built: the store and what is made until then, less what the running
    /// flows and those walked to draw by then, against its whole energy. A job that costs none, or one that makes
    /// energy, is always taken: it is the answer to a shortage (econ.rs `is_e_answer`)
    fn e_pays(&self, i: usize, t: f32, walk: f32, power: f32) -> bool {
        let f = &self.flows[i];
        if !f.takes_energy() || !f.left.is_finite() {
            return true;
        }
        let end = t + walk + f.left / power.max(f32::EPSILON);
        let mut e = self.e + (self.e_make - self.e_upkeep) * (end - t);
        for (j, g) in self.flows.iter().enumerate() {
            if j == i || g.left <= 0.0 || g.start >= end {
                continue;
            }
            let from = g.start.max(t);
            let done = from + g.left;
            e -= g.e * (done.min(end) - from);
            if done < end {
                e += (g.gives_e - g.then_e) * (end - done);
            }
        }
        e >= f.e * f.left
    }

    /// The state as one log line (`[ANV-SIM]`), read back by `examples/sim_check.rs` to play the model again offline.
    pub fn line(&self) -> String {
        let flows: Vec<String> = self
            .flows
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let a = self.after.get(i).copied().flatten();
                format!(
                    "{:.1}:{:.2}:{:.2}:{:.1}:{:.2}:{:.2}:{:.2}:{:.2}:{:.0}:{:.0}:{}{}{}{}{}",
                    a.map_or(f.start, |x| x.1), f.m, f.e, f.left, f.gives_m, f.gives_e, f.then_m, f.then_e, f.sto_m, f.sto_e,
                    if f.rank == NEW { "new".to_string() } else { format!("{:.0}{}", f.rank, if f.low { "-" } else { "" }) },
                    // a reclaim's metal back: a twelfth field, only when there is one
                    if f.back_m > 0.0 || f.makes_m > 0.0 || f.conv_e > 0.0 { format!(":{:.0}", f.back_m) } else { String::new() },
                    // a reclaim's metal a second: a thirteenth field, only when there is one
                    if f.makes_m > 0.0 || f.conv_e > 0.0 { format!(":{:.2}", f.makes_m) } else { String::new() },
                    // a converter to be: the energy a second it will convert, a fourteenth field, only when there is one
                    if f.conv_e > 0.0 { format!(":{:.1}", f.conv_e) } else { String::new() },
                    // a planned job: `>j`, after flow j, its first field the walk
                    a.map_or(String::new(), |x| format!(":>{}", x.0))
                )
            })
            .collect();
        format!(
            "m={:.1}/{:.0} e={:.1}/{:.0} make={:.2}/{:.2} upkeep={:.2} upkept={:.2} conv={:.1}/{:.4} level={:.3} flows={}",
            self.m, self.m_sto, self.e, self.e_sto, self.m_make, self.e_make, self.e_upkeep, self.m_upkept, self.conv_e, self.conv_m_per_e, self.conv_level,
            if flows.is_empty() { "-".to_string() } else { flows.join(";") }
        )
    }

    /// What the game keeps in the stores before a builder on low may build, metal and energy: a fifth of a second's metal
    /// income or a hundredth of the store, two fifths of a second's energy income or a hundredth of the store and never
    /// more than the store, and one of each (`unit_builder_priority.lua` `stallMarginIncMetal`, `stallMarginIncEnergy`,
    /// `stallMarginSto`: the game's own figures)
    fn low_margin(&self) -> (f32, f32) {
        (
            (self.m_make * 0.2).max(self.m_sto * 0.01) + 1.0,
            (self.e_make * 0.4).max(self.e_sto * 0.01).min(self.e_sto) + 1.0,
        )
    }

    /// The state read back from an `[ANV-SIM]` line (`line`), older lines' shorter flows and missing fields taken as the
    /// model then had them; `None` when a field is missing or a flow has a field count no version wrote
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
        // states logged before the extractors' metal was tied to their upkeep (2026-12-04) cut none
        let m_upkept = get("upkept=").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let (conv_e, conv_m_per_e) = pair("conv=")?;
        // states logged before the level was (rs122) read as converting on any stock
        let conv_level = get("level=").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let fl = get("flows=")?;
        let mut after = vec![];
        let flows = if fl == "-" {
            vec![]
        } else {
            fl.split(';')
                .map(|f| {
                    // a planned job (2026-12-06): `>j` last, after flow j
                    let (f, a) = match f.rsplit_once(":>") {
                        Some((h, j)) => (h, j.parse::<usize>().ok()),
                        None => (f, None),
                    };
                    let v: Vec<f32> = f
                        .split(':')
                        .map(|x| x.parse().unwrap_or(f32::INFINITY))
                        .collect();
                    // six fields before labs-to-be were followed (rs122), eight before storage (gate08), ten before the
                    // builder's age (2026-12-04: those read as one age, the jobs in the order logged)
                    after.push(a.map(|j| (j, v.first().copied().unwrap_or(0.0))));
                    // twelve with a reclaim's metal back (2026-12-06), thirteen with a wreck reclaim's metal a second
                    // (2026-12-16), fourteen with a converter's energy a second (2026-12-27)
                    (v.len() == 6 || v.len() == 8 || v.len() == 10 || v.len() == 11 || v.len() == 12 || v.len() == 13 || v.len() == 14).then(|| Flow {
                        start: v[0],
                        m: v[1],
                        e: v[2],
                        left: v[3],
                        gives_m: v[4],
                        gives_e: v[5],
                        then_m: *v.get(6).unwrap_or(&0.0),
                        then_e: *v.get(7).unwrap_or(&0.0),
                        sto_m: *v.get(8).unwrap_or(&0.0),
                        sto_e: *v.get(9).unwrap_or(&0.0),
                        rank: f.split(':').nth(10).filter(|_| v.len() >= 11).map_or(0.0, |r| if r == "new" { NEW } else { r.trim_end_matches('-').parse().unwrap_or(0.0) }),
                        // on low: a `-` after the age, as `[ANV-PRIO]` marks it (2026-12-26; none logged before)
                        low: f.split(':').nth(10).is_some_and(|r| r.ends_with('-')),
                        back_m: *v.get(11).unwrap_or(&0.0),
                        makes_m: *v.get(12).unwrap_or(&0.0),
                        conv_e: *v.get(13).unwrap_or(&0.0),
                        who: 0,
                    })
                })
                .collect::<Option<Vec<_>>>()?
        };
        Some(State {
            gaps: false,
            help: Default::default(),
            coming: Default::default(),
            m,
            e,
            m_sto,
            e_sto,
            m_make,
            e_make,
            e_upkeep,
            m_upkept,
            conv_e,
            conv_m_per_e,
            conv_level,
            flows,
            after: if after.iter().any(|a| a.is_some()) { after } else { vec![] },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests' economy: 100 metal and energy in 1000-stores, 2 metal/s and 25 energy/s made, no upkeep, no
    /// converters, no flows; gap paths recorded
    fn base() -> State {
        State {
            gaps: true,
            help: Default::default(),
            coming: Default::default(),
            m: 100.0,
            e: 100.0,
            m_sto: 1000.0,
            e_sto: 1000.0,
            m_make: 2.0,
            e_make: 25.0,
            e_upkeep: 0.0,
            m_upkept: 0.0,
            conv_e: 0.0,
            conv_m_per_e: 0.0,
            conv_level: 0.0,
            flows: vec![],
            after: vec![],
        }
    }

    /// Metal is short where the builders' next jobs would empty the store, though their plan ends before (sim n16_0
    /// 3:06: 17 metal in the store, 15.8 a second made against 29 drawn, and metal priced as plentiful); not where what
    /// is made carries them, nor for a turret's job, which nobody walks on from
    #[test]
    fn metal_is_short_when_the_builders_carry_on() {
        let state = |m: f32, make: f32, who: u8| {
            let mut st = State { m, m_make: make, e: 1000.0, e_make: 200.0, ..base() };
            let job = |start: f32, left: f32| Flow { start, m: 10.0, e: 10.0, left, who, ..Default::default() };
            // one builder done in 5 s with nothing behind it, and one with a longer job and the next
            st.flows = vec![job(5.0, 5.0), job(0.0, 20.0), job(0.0, 20.0)];
            st.after = vec![None, None, Some((1, 5.0))];
            st
        };
        let short = |st: State| st.metal_short(&st.run(300.0), 10.0, 300.0).0;
        // the plans alone leave metal unbound most of the time
        let st = state(60.0, 10.0, WHO_CON);
        let out = st.run(300.0);
        let (_, secs) = st.metal_short(&out, 10.0, 300.0);
        let planned = out.m_gap.iter().take(secs as usize).filter(|g| **g > 0.0).count() as f32 / secs;
        assert!(planned < 0.1, "planned {planned}");
        assert!(short(st) > planned + 0.2);
        // what is made carries both builders; a full store does as well
        assert_eq!(short(state(60.0, 25.0, WHO_CON)), 0.0);
        assert_eq!(short(state(1000.0, 10.0, WHO_CON)), 0.0);
        // a turret's jobs are not repeated
        assert_eq!(state(60.0, 10.0, WHO_NANO).carry_on(300.0).flows.len(), 3);
    }

    /// `resume_crew` from a recorded run of an order sharing the first positions gives exactly the `Out` of running the
    /// new order from the start
    #[test]
    fn a_run_resumed_from_a_shared_prefix_is_the_run_from_the_start() {
        // order A = jobs 0..5; order B = A with a copy of job 1 after it: the same first two positions
        let job = |m: f32, e: f32, left: f32, gm: f32, ge: f32| Flow {
            start: 0.0, m, e, left, gives_m: gm, gives_e: ge, then_m: 0.0, then_e: 0.0, ..Default::default()
        };
        let jobs = [
            job(2.0, 20.0, 15.0, 2.0, 0.0),
            job(1.0, 0.0, 10.0, 0.0, 20.0),
            job(5.0, 30.0, 40.0, 0.0, 0.0),
            job(2.0, 20.0, 15.0, 1.5, 0.0),
            job(1.0, 0.0, 10.0, 0.0, 20.0),
        ];
        let lab = Flow { then_m: 3.0, then_e: 20.0, ..job(6.0, 40.0, 30.0, 0.0, 0.0) };
        let mk = |order: &[usize]| {
            let mut st = base();
            st.flows.push(job(1.0, 5.0, 8.0, 0.0, 0.0));
            let k0 = st.flows.len();
            for &m in order {
                st.flows.push(if m == 5 { lab.clone() } else { jobs[m].clone() });
            }
            let n = order.len();
            let crew = Crew {
                rank: 0.0,
                pool: (k0..k0 + n).collect(),
                first_walk: order.iter().map(|&m| 3.0 + m as f32).collect(),
                walk: order.iter().map(|&a| order.iter().map(|&b| if a == b { 0.0 } else { 2.0 + (a + b) as f32 }).collect()).collect(),
                lab: order.iter().position(|&m| m == 5),
                unit_m: 50.0,
                power: 0.8,
                slow: 1.1,
                ..Default::default()
            };
            (st, crew, k0)
        };
        let a = [0, 5, 1, 2, 3, 4];
        let (sa, ca, k0) = mk(&a);
        let (_, rec) = sa.run_crew_rec(400.0, &ca);
        for p in 0..a.len() {
            let mut b = a.to_vec();
            b.insert(p + 1, a[p]);
            let (sb, cb, _) = mk(&b);
            let full = sb.run_crew(400.0, &cb);
            let (res, _) = sb.resume_crew(&rec, k0, p + 1, 400.0, &cb, true);
            assert_eq!(full, res, "copy after position {p}");
        }
        // the same with jobs passed over for want of energy, at each step of a short store: the plant (30 s of 40) and
        // a dear job wait, and what stands after them is taken first
        for e in [0.0, 60.0, 150.0, 400.0] {
            let poor = |order: &[usize]| {
                let (mut st, crew, k0) = mk(order);
                st.e = e;
                st.e_make = 6.0;
                (st, crew, k0)
            };
            let (sa, ca, k0) = poor(&a);
            let (_, rec) = sa.run_crew_rec(400.0, &ca);
            for p in 0..a.len() {
                let mut b = a.to_vec();
                b.insert(p + 1, a[p]);
                let (sb, cb, _) = poor(&b);
                let full = sb.run_crew(400.0, &cb);
                let (res, _) = sb.resume_crew(&rec, k0, p + 1, 400.0, &cb, true);
                assert_eq!(full, res, "copy after position {p}, store {e}");
            }
        }
    }

    /// v1a245 f=422: the factory waits for energy; the Solar goes before it, the radar, which would take that energy, does not.
    /// With the energy there each keeps its place
    #[test]
    fn a_job_waiting_for_energy_keeps_it() {
        let play = |e: f32| {
            let mut s = State { m: 1000.0, e, e_make: 10.0, ..base() };
            s.flows.push(Flow { m: 5.0, e: 50.0, left: 10.0, ..Default::default() });
            s.flows.push(Flow { m: 1.0, e: 30.0, left: 10.0, ..Default::default() });
            s.flows.push(Flow { m: 15.0, left: 10.0, gives_e: 20.0, ..Default::default() });
            let crew = Crew { pool: vec![0, 1, 2], first_walk: vec![0.0; 3], walk: vec![vec![0.0; 3]; 3], power: 1.0, slow: 1.0, ..Default::default() };
            s.run_crew(120.0, &crew).done
        };
        let d = play(350.0);
        assert!(d[2] < d[0] && d[0] < d[1], "Solar, factory, radar: {d:?}");
        let d = play(900.0);
        assert!(d[0] < d[1] && d[1] < d[2], "as ordered: {d:?}");
    }

    /// A builder passes over the job whose energy won't be there and takes the next it can pay, as the game does; the
    /// one passed over is taken once its energy has come. With the energy there the order stands as it is given.
    /// Without this the second job was begun at once on an empty store (v1a182 f=2, the extractor after the plant)
    #[test]
    fn a_builder_passes_over_the_job_it_cant_pay() {
        let play = |e: f32| {
            let mut s = State {
                m: 1000.0,
                e,
                e_make: 10.0,
                ..base()
            };
            // a job of 500 energy, then a Solar: no energy, 20 a second once it stands
            s.flows.push(Flow { m: 5.0, e: 50.0, left: 10.0, ..Default::default() });
            s.flows.push(Flow { m: 15.0, left: 10.0, gives_e: 20.0, ..Default::default() });
            let crew = Crew {
                pool: vec![0, 1],
                first_walk: vec![0.0, 0.0],
                walk: vec![vec![0.0; 2]; 2],
                power: 1.0,
                slow: 1.0,
                ..Default::default()
            };
            let o = s.run_crew(120.0, &crew);
            (o.done[0], o.done[1])
        };
        let (dear, solar) = play(0.0);
        assert!(solar < 12.0, "the one it can pay comes first: {solar}");
        assert!(dear > solar && dear.is_finite(), "the dear one is taken once it is paid for: {dear}");
        let (dear, solar) = play(900.0);
        assert!(dear < 12.0 && solar > dear, "with the energy there the order stands: {dear}, {solar}");
    }

    /// An energy shortage slows a job (and its metal draw) to the pace energy covers rather than stopping it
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
            ..Default::default()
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

    /// A producer starting at 2 s and needing 5 s is done at 7 s and adds its energy income from then on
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
            ..Default::default()
        });
        let o = s.run(20.0);
        assert!((o.done[0] - 7.0).abs() < 0.01, "{:?}", o.done);
        assert!(o.e > 100.0 + 25.0 * 20.0 + 80.0 * 12.0, "{}", o.e);
    }

    /// A converter being built converts once it stands: energy above the store's level turns to metal, and with none
    /// spare it brings nothing. Its line reads back the same
    #[test]
    fn a_converter_to_be_makes_metal_only_of_spare_energy() {
        let run = |conv_e: f32, e_make: f32| {
            let mut s = State { m: 0.0, m_sto: 1e6, m_make: 0.0, e: 1000.0, e_sto: 1000.0, e_make, e_upkeep: 0.0, conv_e: 0.0, conv_m_per_e: 0.02, conv_level: 0.75, ..base() };
            s.flows.push(Flow { left: 5.0, conv_e, ..Default::default() });
            let back = State::parse(&s.line()).unwrap();
            assert_eq!(back.flows[0].conv_e, conv_e);
            s.run(30.0).m
        };
        assert!(run(70.0, 100.0) > run(0.0, 100.0) + 20.0, "{} {}", run(70.0, 100.0), run(0.0, 100.0));
        // the store's top quarter is all there is to convert without an income: 250 energy, 5 metal
        assert!(run(70.0, 0.0) <= 5.1, "{}", run(70.0, 0.0));
    }

    /// A finished lab's production (`made`) is bounded by the energy banked and made, not by its full draw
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
            ..Default::default()
        });
        let o = s.run(25.0);
        assert!(
            (o.made[0] - (25.0 * 5.0 + 25.0 * 20.0) * 2.0 / 40.0).abs() < 0.5,
            "{:?}",
            o.made
        );
    }

    /// `stood` weighs a lab's metal by the share of the run it stands after it is made: half of `made` for a lab
    /// running all along, far less for one up only halfway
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
            ..Default::default()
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

    /// A job queued with `run_after` starts once the job before it is done plus its walk (done at 5 s, walk 4 s, 3 s of
    /// work: done near 12 s)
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
            ..Default::default()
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
            ..Default::default()
        });
        let o = s.run_after(20.0, &[None, Some((0, 4.0))]);
        assert!(
            (o.done[0] - 5.0).abs() < 0.01 && (o.done[1] - 12.0).abs() < 1.01,
            "{:?}",
            o.done
        );
    }

    /// In a crew run the lab's constructor takes the job left waiting while the commander builds another, and the lab
    /// turns to the army once no job waits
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
            ..Default::default()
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
                ..Default::default()
            });
        }
        let c = Crew {
            rank: 0.0,
            pool: vec![0, 1, 2],
            first_walk: vec![0.0; 3],
            walk: vec![vec![0.0; 3]; 3],
            lab: Some(0),
            unit_m: 10.0,
            power: 1.0,
            slow: 1.0,
            ..Default::default()
        };
        let o = s.run_crew(60.0, &c);
        assert_eq!(o.builders, 1);
        assert!(o.done[2] < 33.0 && o.done[1] < 28.0, "{:?}", o.done);
        // with no job waiting, the lab makes the army
        assert!(o.made[0] > 2.0 * 20.0, "{:?}", o.made);
    }

    /// The plan carried out is the plan played: a factory the store can't pay for is passed over for the Solar behind it,
    /// and the order says so; with the energy there it goes first, as ordered
    #[test]
    fn an_order_is_carried_out_as_its_run_took_it() {
        let run = |e: f32| {
            let mut s = base();
            s.e = e;
            s.e_sto = 5000.0;
            s.e_make = 30.0;
            s.flows = vec![
                Flow { m: 20.0, e: 60.0, left: 25.0, ..Default::default() },
                Flow { m: 15.0, e: 0.0, left: 9.0, gives_e: 20.0, ..Default::default() },
            ];
            let c = Crew { pool: vec![0, 1], first_walk: vec![0.0; 2], walk: vec![vec![0.0; 2]; 2], slow: 1.0, ..Default::default() };
            s.run_crew(200.0, &c).took
        };
        let (factory, solar) = (7, 3);
        assert_eq!(as_taken(&[factory, solar], &run(100.0)), [solar, factory]);
        assert_eq!(as_taken(&[factory, solar], &run(4000.0)), [factory, solar]);
        // what comes after the first keeps its order, whenever the run took it
        assert_eq!(as_taken(&[factory, solar, 5], &[1, 2, 0]), [solar, factory, 5]);
    }

    /// A state written by `line` parses back with its flow, an infinite `left` (a lab producing) kept infinite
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
            ..Default::default()
        });
        let p = State::parse(&s.line()).unwrap();
        assert_eq!(p.flows.len(), 1);
        assert!(p.flows[0].left.is_infinite());
    }

    /// The engine's build step (`CUnit::AddBuildPower`): a builder takes a whole step or none each frame, in creation order, round after round,
    /// out of income that lands in lumps. With metal for one job's draw, both jobs step in rounds (v1a42 0:25-0:55: the
    /// commander 18%, the Vehicle Plant 19%) and the older one takes the round's rest: it ends first, neither at full
    #[test]
    fn a_shortage_is_shared_in_rounds_the_rest_to_the_oldest() {
        let mut s = base();
        s.m = 0.0;
        s.m_make = 5.0;
        s.e = 1000.0;
        s.e_sto = 1000.0;
        let job = |rank: f32| Flow { m: 5.0, e: 0.0, left: 10.0, rank, ..Default::default() };
        s.flows = vec![job(900.0), job(30.0)];
        let o = s.run(30.0);
        assert!(o.done[1] > 15.0 && o.done[1] < 20.5, "the older builder's job at about half: {:?}", o.done);
        assert!(o.done[0] >= o.done[1] && o.done[0] < 24.0, "the younger one's no sooner, and not after a whole job: {:?}", o.done);
        let p = State::parse(&s.line()).unwrap();
        assert_eq!(p.flows[0].rank, 900.0);
    }

    /// The Gantry's builder on low beside work on high that takes the whole income stands still, however old it is, and
    /// the work on high runs at full (v1a143 f=55950-56700: told 36 metal a second, the frame decayed)
    #[test]
    fn a_job_on_low_stands_while_those_on_high_take_it_all() {
        let mut s = base();
        (s.m, s.m_make, s.e, s.e_sto, s.e_make, s.e_upkeep, s.conv_e) = (0.0, 5.0, 1000.0, 1000.0, 0.0, 0.0, 0.0);
        let job = |rank: f32, low: bool| Flow { m: 5.0, e: 10.0, left: 10.0, rank, low, ..Default::default() };
        s.flows = vec![job(30.0, true), job(900.0, false)];
        let o = s.run(9.0);
        assert!(o.done[1].is_infinite() && o.done[0].is_infinite());
        assert!((o.e - 910.0).abs() < 5.0, "the energy of the one on high alone: {}", o.e);
        let o = s.run(30.0);
        assert!(o.done[1] < 10.6, "the one on high at full: {:?}", o.done);
        // ten seconds of the other, the margin of 11 filled at 5 a second, then its own 50 metal
        assert!((o.done[0] - 22.2).abs() < 0.5, "the one on low after it: {:?}", o.done);
        let p = State::parse(&s.line()).unwrap();
        assert!(p.flows[0].low && !p.flows[1].low && p.flows[0].rank == 30.0);
    }

    /// v1a215 T0 at 3:42: 300 metal in store on 6 a second, jobs asking 30 metal and 300 energy, 100 energy made. The energy
    /// missing is what those 300 metal lack once, not every second they lie there. The opposite: with 30 metal a second
    /// coming in the 200 energy are missing to the end. The mirror: 1,000 energy waits for metal once
    #[test]
    fn metal_waits_for_energy_once() {
        let gaps = |m: f32, m_make: f32, e: f32, e_make: f32| {
            let mut s = State { m, m_sto: 1000.0, e, e_sto: 1000.0, m_make, e_make, gaps: true, ..Default::default() };
            s.flows = vec![Flow { m: 30.0, e: 300.0, left: f32::INFINITY, ..Default::default() }];
            let o = s.run(300.0);
            assert_eq!(o.e_gap.len(), 300);
            (o.e_gap.iter().sum::<f32>(), o.m_gap.iter().sum::<f32>())
        };
        let (short, _) = gaps(300.0, 6.0, 0.0, 100.0);
        assert!(short > 1500.0 && short < 4500.0, "{short}");
        let (short, _) = gaps(300.0, 30.0, 0.0, 100.0);
        assert!((short - 60000.0).abs() < 1000.0, "{short}");
        let (_, short) = gaps(0.0, 10.0, 1000.0, 60.0);
        assert!(short > 20.0 && short < 150.0, "{short}");
    }

    /// v1a216 T1 at 5:13: 14 metal in a store of 1,400, making 17, the energy store full, jobs on low asking 41. They stand
    /// still for metal, so metal is short in every second. The opposites: jobs on low that the income covers lack nothing, and
    /// with every job on high what is short is what the whole store can't pay, as before
    #[test]
    fn metal_held_back_from_jobs_on_low_is_metal_short() {
        let short = |low: bool, m: f32| {
            let mut s = State { m: 14.0, m_sto: 1400.0, e: 1500.0, e_sto: 1500.0, m_make: 17.0, e_make: 200.0, gaps: true, ..Default::default() };
            s.flows = (0..4).map(|i| Flow { m: m / 4.0, e: 0.0, left: 500.0, rank: i as f32, low, ..Default::default() }).collect();
            let out = s.run(20.0);
            out.m_gap.iter().filter(|g| **g > 0.0).count()
        };
        assert!(short(true, 25.0) >= 19, "{}", short(true, 25.0));
        assert_eq!(short(true, 12.0), 0);
        assert!(short(false, 41.0) >= 19);
        assert_eq!(may_take(30.0, 10.0, 0.0, 15.0), 30.0);
        assert_eq!(may_take(30.0, 10.0, 41.0, 15.0), 15.0);
        assert_eq!(may_take(8.0, 10.0, 41.0, 15.0), 8.0);
    }

    /// The opposite: with enough for all a job on low builds at full, and alone on a short income it takes all of it but
    /// the margin; of two on low the small one fits each little that comes in and the large one gets the rest
    #[test]
    fn a_job_on_low_builds_out_of_what_is_left() {
        let mut s = base();
        (s.m, s.m_make, s.e, s.e_sto, s.e_make, s.e_upkeep, s.conv_e) = (500.0, 20.0, 1000.0, 1000.0, 0.0, 0.0, 0.0);
        let job = |m: f32, left: f32| Flow { m, e: 0.0, left, rank: 30.0, low: true, ..Default::default() };
        s.flows = vec![job(5.0, 10.0), Flow { low: false, ..job(5.0, 10.0) }];
        let o = s.run(30.0);
        assert!(o.done[0] < 10.6 && o.done[1] < 10.6, "enough for both: {:?}", o.done);
        (s.m, s.m_make) = (0.0, 5.0);
        s.flows = vec![job(10.0, 10.0)];
        let o = s.run(60.0);
        assert!(o.done[0] > 19.9 && o.done[0] < 24.0, "alone at half pace: {:?}", o.done);
        s.flows = vec![job(20.0, 10.0), job(2.0, 10.0)];
        let o = s.run(200.0);
        assert!(o.done[1] < 14.0, "the small one at full: {:?}", o.done);
        assert!(o.done[0] > 43.0 && o.done[0] < 50.0, "the large one out of the rest: {:?}", o.done);
    }
}
