//! Economy: what each builder does next and what each lab makes next, by one valuation (metal equivalent over the
//! horizon per second of the builder's or lab's time).
use super::army::Force;
use super::{Brain, FIELD, FPS, KINDS, LOOK, PLAN, SITE, SLOW, SPOT, WALK};
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::world::Job;
use std::collections::BTreeMap;

/// The share of a job's time (`busy` seconds from now) after the enemy can first be there (`reach` seconds from now).
fn exposure(reach: f32, busy: f32) -> f32 {
    ((busy - reach).max(0.0) / busy.max(f32::EPSILON)).min(1.0)
}

/// The length of the segment a-b (on the ground plane) inside the circle of radius r about c.
fn chord(a: Vec3, b: Vec3, c: Vec3, r: f32) -> f32 {
    chord_span(a, b, c, r).map_or(0.0, |(lo, hi)| hi - lo)
}

/// The stretch of the segment a-b (distances from a) inside the disc of radius r about c, if any.
fn chord_span(a: Vec3, b: Vec3, c: Vec3, r: f32) -> Option<(f32, f32)> {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let len = (dx * dx + dz * dz).sqrt();
    if len <= f32::EPSILON {
        return None;
    }
    let (ux, uz) = (dx / len, dz / len);
    // the foot of c on the line, as a distance from a, and c's distance from the line
    let along = (c.x - a.x) * ux + (c.z - a.z) * uz;
    let off2 = (c.x - a.x).powi(2) + (c.z - a.z).powi(2) - along * along;
    if off2 >= r * r {
        return None;
    }
    let half = (r * r - off2).sqrt();
    let (lo, hi) = ((along - half).max(0.0), (along + half).min(len));
    (hi > lo).then_some((lo, hi))
}

/// The length of the union of stretches on a line.
fn span_union(mut s: Vec<(f32, f32)>) -> f32 {
    s.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut total = 0.0;
    let mut cur: Option<(f32, f32)> = None;
    for (lo, hi) in s {
        cur = match cur {
            Some((a, b)) if lo <= b => Some((a, b.max(hi))),
            Some((a, b)) => {
                total += b - a;
                Some((lo, hi))
            }
            None => Some((lo, hi)),
        };
    }
    total + cur.map_or(0.0, |(a, b)| b - a)
}

/// Expected energy per second of an energy building: its make minus its upkeep, plus wind (the engine's wind is drawn
/// uniformly between the map's min and max and a turbine yields at most its generator size: the mean of min(w, g)),
/// plus tidal.
pub fn energy_rate(d: &Def, g: &Game) -> f32 {
    let mut e = d.make_e - d.upkeep_e;
    if d.wind_gen > 0.0 {
        let (a, b) = g.wind();
        let w = d.wind_gen;
        e += if b <= a {
            a.min(w)
        } else if w >= b {
            (a + b) / 2.0
        } else if w <= a {
            w
        } else {
            ((w * w - a * a) / 2.0 + w * (b - w)) / (b - a)
        };
    }
    if d.tidal_gen > 0.0 {
        // the engine multiplies: a tidal generator makes the map's tide times its tidalgenerator (1 for every tidal
        // plant); taken as a cap, every one was worth 1 energy/s - on Hooked 1.1.1 (tidalStrength=80) an 80th of it
        e += g.tidal() * d.tidal_gen;
    }
    e
}

#[derive(Debug, Clone, Default)]
pub struct Eco {
    pub m_inc: f32,
    pub e_inc: f32,
    pub m_cur: f32,
    pub e_cur: f32,
    pub m_sto: f32,
    pub e_sto: f32,
    /// what our builders and labs would spend per second fully supplied (metal, energy)
    pub dem_m: f32,
    pub dem_e: f32,
    /// metal per energy: what an energy unit is worth now
    pub p_e: f32,
    /// what a metal is worth now (1 = itself; more while our spending waits on metal)
    pub p_m: f32,
    /// what a metal of our current spending turns into, at face value
    pub use_m: f32,
    /// metal/s we are committed to spend: builders on their jobs (job metal / busy seconds) and producing labs
    pub spend_m: f32,
    /// what surplus energy is worth (metal per energy): a converter's rate if we own one, else nothing
    pub e_floor: f32,
    /// producers being built (started, not finished): (energy/s, seconds until done at the build power on it)
    pub e_coming: Vec<(f32, f32)>,
    /// energy/s our standing units draw whatever is built (extractors 3 each, radar...): paid before anything else
    pub e_upkeep: f32,
    /// energy/s our builders and labs draw fully supplied (dem_e less the upkeep)
    pub e_build: f32,
    /// metal/s we make with every upkeep paid: what stands makes, extractors at their spots' yield
    pub m_full: f32,
}

impl Eco {
    /// Energy/s still missing over the `left` seconds that begin `after` seconds from now (a producer's life once it is
    /// up): the energy our spending draws at the pace metal lets it run, less the income, the producers being built
    /// over the part of that time they stand, and the stock still in store by then, spread over it (rs038: solars won
    /// every pick with the store at 1394 of 1450, against a demand metal could not pay for)
    pub fn e_short(&self, after: f32, left: f32) -> f32 {
        self.e_short_with(after, left, 0.0)
    }

    /// The same, with `extra` energy/s more drawn over that time: a spender we are about to build.
    pub fn e_short_with(&self, after: f32, left: f32, extra: f32) -> f32 {
        // the upkeep is drawn whatever metal does, and the engine pays it before it adds an extractor's metal: short of
        // it the extractors stop and metal falls with energy, so the pace metal sets is the pace with them paid (rs052:
        // energy stalled 3:00-6:00, metal 11.2 -> 6.6 with 7 extractors standing, short=0.0 on every wind and solar)
        let left = left.max(f32::EPSILON);
        let after = after.max(0.0);
        // a store is spent until the producer is up: what is left of it then is what covers its life (rs119: at 0:49 the
        // store's 583 against a net draw of ~35/s ran dry in ~17 s, but was spread over a Tidal's life starting 70 s on -
        // `short=0.0` on the Tidal and the Solar, energy at 0 at 2:00 with 750 metal banked)
        let m_net = self.dem_m - self.m_full.max(self.m_inc);
        let m_then = (self.m_cur - m_net.max(0.0) * after).max(0.0);
        let run =
            ((self.m_full.max(self.m_inc) + m_then / left) / self.dem_m.max(f32::EPSILON)).min(1.0);
        let draw = self.e_build * run + self.e_upkeep - self.e_inc + extra;
        let e_then = (self.e_cur - draw.max(0.0) * after).max(0.0);
        // a producer being built gives from when it is done, for the part of the time it stands (rs118: a Tidal
        // Generator frame in the pond counted +80 from f=2500 while it was built on an empty store until f=3750;
        // `short=0.0` on every solar, energy at 0 from 1:40 to 2:05 with 750 metal banked)
        let coming: f32 = self
            .e_coming
            .iter()
            .map(|&(e, t)| e * ((after + left - t) / left).clamp(0.0, 1.0))
            .sum();
        (draw - coming - e_then / left).max(0.0)
    }
}

/// What a builder's last full pick chose after the job it took: the rest of the best order, followed job by job while
/// nothing it rests on changed (owner, 2026-12-02: "idk why you have to requery ANYTHING more than once"; #125). A
/// player keeps a build order until something happens; weighed again at every free moment, the same search asked the
/// same walks again (rs275: `path waypoint@jobs` 434k of 849k questions at 31:00 answered as before)
#[derive(Debug, Clone)]
pub struct Plan {
    /// the jobs still to do, in order: each at the site the search placed it from the job before, busy for the walk from
    /// there and its build, and whether no seen fighter could reach it before it was done when planned
    pub jobs: std::collections::VecDeque<(Pick, bool)>,
    /// `Brain::plan_gen` when made: a building or builder lost or hit, a lab done since, and every plan is weighed again
    pub gen: u64,
    /// `Brain::wreck_gen` the wrecks were last weighed at, and the best wreck's value a second then (none: none paid)
    pub wreck_gen: u64,
    pub wreck_rate: Option<f32>,
    /// the economy's state (metal, energy) when made: `Brain::eco_class`
    pub eco: (u8, u8),
    pub frame: i32,
}

#[derive(Debug, Clone)]
pub struct Pick {
    pub def: i32,
    pub pos: Vec3,
    pub value: f32,
    /// the value with metal and energy at face (1 and the converter's rate): what the job's metal turns into by itself
    pub face: f32,
    pub busy: f32,
    pub what: &'static str,
    /// the inputs of the value, for the log
    pub note: String,
    /// seconds from now before which the job holds nothing: a tower guards from when a raid can first reach its
    /// site, and standing earlier buys nothing more (0: from when it stands)
    pub from: f32,
}

/// The job an assisting builder helps: its def, the frame's key (none for a lab's unit), where, and the helped unit's def
type Helped<'a> = (&'a Def, Option<(i32, i32, i32)>, Vec3, &'a Def);

impl Brain {
    /// The draw of a lab producing: its build power x the mean cost per build-second of the mobile units it makes.
    pub fn lab_draw(&self, lab: &Def) -> (f32, f32) {
        let prods: Vec<&Def> = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && d.build_time > 0.0)
            .collect();
        if prods.is_empty() {
            return (0.0, 0.0);
        }
        let n = prods.len() as f32;
        let m = prods.iter().map(|d| d.cost_m / d.build_time).sum::<f32>() / n;
        let e = prods.iter().map(|d| d.cost_e / d.build_time).sum::<f32>() / n;
        (lab.build_speed * m, lab.build_speed * e)
    }

    pub fn eco(&self, g: &Game) -> Eco {
        let mut dem_m = 0.0;
        let mut dem_e = 0.0;
        // what our metal goes to: the engine's measured draw (below), and the builders still walking to their sites at
        // the rate each job was priced at. Summed from every job's price, walks and shared sites included, it read
        // `spend=57.8` on an income of 45.6 with the store overflowing 9:00-11:00 (rs104: banked=2347/2350, a lab at
        // v=-1920 on `free=0.0`, 16 builders mostly walking 162-170 s to far extractors) - metal thrown away as spent
        let mut walking = 0.0;
        // what the metal our consumers draw turns into, weighted by their draw
        let (mut worth, mut drawn) = (0.0, 0.0);
        // the metal the jobs under way still owe: what our spending can draw from the store before it ends
        let mut owed = 0.0;
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if d.factory {
                // a producing lab draws its build power x the cost per build-second of the unit it makes now
                if let Some((u, vpm)) = self
                    .fac_order
                    .get(&o.id)
                    .and_then(|&(_, u, v)| self.def(u).map(|u| (u, v)))
                    .filter(|p| p.0.build_time > 0.0)
                {
                    let (m, e) = (
                        d.build_speed * u.cost_m / u.build_time,
                        d.build_speed * u.cost_e / u.build_time,
                    );
                    dem_m += m;
                    dem_e += e;
                    worth += m * vpm;
                    drawn += m;
                    owed += u.cost_m;
                }
            } else if let Job::Assist(t) = o.job {
                // an assisting builder draws its own build power at the rate of the job it helps - a lab's unit, a
                // building under way - once within reach of it. Left out, the jobs read 7.9 m/s against an engine pull of
                // 40-75 with the store empty 13:20-14:15, and a third Bot Lab was begun on `free=3.4` (rs226 f=25605; the
                // pull, read at one frame, had dropped to 9.6 as a burst refilled the store for an instant)
                let Some(h) = self.world.own.get(&t) else {
                    continue;
                };
                let Some(hd) = self.def(h.def) else { continue };
                let job = if hd.factory {
                    self.fac_order.get(&t).and_then(|&(_, u, _)| self.def(u))
                } else if let Job::Build { def, .. } = h.job {
                    self.def(def)
                } else if !h.done {
                    Some(hd)
                } else {
                    None
                };
                if let Some(b) = job.filter(|b| b.build_time > 0.0) {
                    if o.pos.d2(&h.pos)
                        <= d.build_distance + (hd.xsize.max(hd.zsize) * 8) as f32 / 2.0
                    {
                        let m = d.build_speed * b.cost_m / b.build_time;
                        dem_m += m;
                        dem_e += d.build_speed * b.cost_e / b.build_time;
                        worth += m * o.vpm;
                        drawn += m;
                    }
                }
            } else if let Job::Build { def, pos } = o.job {
                // a builder draws only once it is at the site - within its build distance of the footprint's edge
                // (footprints are in 8-elmo squares); on the way it draws nothing. Counted from the order, the demand
                // ran 44 m/s against 32 drawn with the store full 7:00-10:00, which read metal as binding and energy as
                // never short while the lab had no free energy (rs055: banked=1875/1900, short=0.0, eFree=0.0)
                let at = |b: &Def| {
                    o.pos.d2(&pos) <= d.build_distance + (b.xsize.max(b.zsize) * 8) as f32 / 2.0
                };
                // on the way, it will draw: what it owes once there counts as spent ahead (at the site, the engine's
                // measure below has it)
                if self.def(def).is_some_and(|b| !at(b)) {
                    walking += o.spend;
                }
                if let Some(b) = self.def(def).filter(|b| b.build_time > 0.0 && at(b)) {
                    let m = d.build_speed * b.cost_m / b.build_time;
                    dem_m += m;
                    dem_e += d.build_speed * b.cost_e / b.build_time;
                    worth += m * o.vpm;
                    drawn += m;
                    // the job's cost less what it has drawn since it began (spend = cost / busy seconds)
                    owed += (b.cost_m - o.spend * (g.frame - o.job_frame) as f32 / FPS).max(0.0);
                }
            }
        }
        // what the engine says everything draws (unit upkeep, a lab between our orders, any build we did not order)
        // is demand too: our own sum missed it (rs040: pE=0.000 dem=4.9/81.8 with the energy store empty 3:00-6:00)
        // While the store holds stock what is drawn is what is used; only an empty store (less than a frame of the
        // pull) leaves demand unmet, and then the pull is the demand (rs042: a pull of 54.9 on an income of 50 with the
        // store full for minutes read as no free energy, and the lab was never built)
        // "Empty" is for as long as our jobs under way still run (owed over our metal draw): a store that can't cover
        // the pull beyond income that long will run dry while they run (rs044: e=179/2500 with the pull above income,
        // read as stock; pE=0 and six builders started labs inside 90 frames). A burst shorter than the stock is not a
        // shortage (rs042).
        let run = if dem_m > 0.0 { owed / dem_m } else { 0.0 };
        let drawn_of = |r| {
            if g.current(r) <= (g.pull(r) - g.income(r)).max(0.0) * run + g.pull(r) / FPS {
                g.pull(r)
            } else {
                g.usage(r)
            }
        };
        // what stands draws (upkeep, read from the defs: extractors 3/s each) and makes with that upkeep paid; a converter's
        // draw is its own choice (it switches off short), so it is not upkeep
        let (mut e_upkeep, mut m_full) = (0.0, 0.0);
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            // the engine gives a producer's output as negative upkeep (a solar -20): that is income, not draw (rs053:
            // upkeep=-62.0)
            if d.param("energyconv_capacity").is_none() {
                e_upkeep += d.upkeep_e.max(0.0);
            }
            m_full += d.make_m;
            if d.extracts > 0.0 {
                m_full += self
                    .spots
                    .iter()
                    .map(|s| (s.pos.d2(&o.pos), s.metal))
                    .min_by(|x, y| x.0.total_cmp(&y.0))
                    .map_or(0.0, |x| x.1)
                    * d.extracts;
            }
        }
        // what our building draws in energy: our own sum, or what the engine measures drawn less the upkeep and our
        // converters' share when that is more - our sum misses builders between our orders and assisting labs (rs105:
        // the pull 477/s on an income of 387 at 10:00 read `short=12.0`; energy stalled at 1, 5, 7, 8 and 10 min)
        let conv_e: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter_map(|d| {
                d.param("energyconv_capacity")
                    .and_then(|v| v.parse::<f32>().ok())
            })
            .sum();
        // - but converters run on stock only (BAR's converters switch off as the store falls below their level): with the
        // store empty they draw nothing, and taking their capacity off the pull then read a stall as no shortage (rs106:
        // `short=0.0` on every wind 10:00-15:00 with the energy store at 0 and eight converters standing)
        let dry = g.current(g.res_e)
            <= (g.pull(g.res_e) - g.income(g.res_e)).max(0.0) * run + g.pull(g.res_e) / FPS;
        let conv_e = if dry { 0.0 } else { conv_e };
        let e_build = dem_e.max(drawn_of(g.res_e) - e_upkeep - conv_e);
        let (dem_m, dem_e) = (
            dem_m.max(drawn_of(g.res_m)),
            (dem_e + e_upkeep).max(drawn_of(g.res_e)),
        );
        // spent: what is drawn now (the pull while the store runs dry, else the use) and what walking builders will draw
        // - and never less than what our jobs at their sites want (`dem_m`): a short store slows them all, and what they
        // draw then is the income, not what is left over. Read as drawn, the shortfall was free metal for one more lab
        // (rs207 f=10515: `dem=12.0 mInc=7.2 spend=6.2`, the store at 2/1250, `free=1.8` - a third Bot Lab begun at 5:52
        // with two standing and every job slowed)
        let spend_m = drawn_of(g.res_m).max(dem_m) + walking;
        let e_inc = g.income(g.res_e);
        // surplus energy is metal only through a converter we own; without one it overflows the store
        // - or one we can put up: a builder of ours that has a converter among its options makes surplus metal of it at
        // the converter's rate once it stands, and that is what a player builds energy for where metal spots are few
        // (Hooked: 6 spots, ~18 metal/s at most; BARb reached 34.3 at 15:00 in rs113 on energy 558 while ours sat at
        // 117-124 from 2:00 to 15:00, `energy:armsolar ... short=0.0` and no converter, as neither was worth building
        // before the other stood)
        let converts = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .any(|d| {
                d.param("energyconv_capacity").is_some()
                    || (d.builder
                        && d.options
                            .iter()
                            .filter_map(|&i| self.def(i))
                            .any(|c| c.param("energyconv_capacity").is_some()))
            });
        let floor = if converts {
            1.0 / self.defs.e_per_m
        } else {
            0.0
        };
        let (m_inc, m_cur) = (self.metal_flow(g, g.income(g.res_m)), g.current(g.res_m));
        // what a metal of our spending turns into: the jobs' own values over their costs (never below itself - a job
        // worth less than its metal is not taken)
        let use_m = if drawn > 0.0 {
            (worth / drawn).max(1.0)
        } else {
            1.0
        };
        // metal is worth that while our spending is held back by it - the store runs dry before the jobs under way are
        // paid: they draw `owed` over owed/dem_m seconds, income covering m_inc of each dem_m. Metal that would only
        // pile up is stock, worth itself (rs043: a 20 s job's draw taken over the 450 s horizon read pM=4.10 with the
        // store at 1146/1150)
        // and metal is spent no faster than energy lets the jobs run: short of energy, the engine runs every job at the
        // share income and stock cover, metal draw with them (rs047: pM=4.84 against pE=0.51 with energy stalled 9:00-15:00
        // and metal banked 3120/3300 - 94 constructors and extractors bought against 11 energy buildings)
        let e_cover = if dem_e > 0.0 {
            ((e_inc + g.current(g.res_e) / run.max(1.0 / FPS)) / dem_e).min(1.0)
        } else {
            1.0
        };
        let dem_run = dem_m * e_cover;
        let bound = dem_run > m_inc && m_cur < owed * (1.0 - m_inc / dem_run);
        let p_m = if bound { use_m } else { 1.0 };
        // energy short of what our spending needs: each energy lets dem_m/dem_e metal be spent, and that metal turns
        // into what the jobs are worth (the energy holds them back, not the metal); otherwise energy is worth what the
        // game's converter makes of it
        // and the metal our extractors fail to make for want of their upkeep is held back by energy too (rs052: m_inc 6.6
        // against 11.2 with the extractors standing, while energy was valued only for the building it let run)
        let lost_m = (m_full - m_inc).max(0.0);
        let p_e = if dem_e > 0.0 && e_inc < dem_e {
            ((dem_m * use_m + lost_m) / dem_e).max(floor)
        } else {
            floor
        };
        Eco {
            m_inc, e_inc, m_cur, e_cur: g.current(g.res_e),
            m_sto: g.storage(g.res_m), e_sto: g.storage(g.res_e), dem_m, dem_e, p_e, p_m, use_m, spend_m, e_floor: floor,
            e_coming: self.world.own.values().filter(|o| !o.done).filter_map(|o| self.def(o.def).map(|d| (o, d))).filter(|(_, d)| energy_rate(d, g) > 0.0).map(|(o, d)| {
                // the build power on it: our builders at work on this frame, each at the pace energy lets it run
                let bp: f32 = self.world.own.values().filter(|b| matches!(b.job, Job::Build { def, pos } if def == o.def && pos.d2(&o.pos) <= (d.xsize.max(d.zsize) * 8) as f32))
                    .filter_map(|b| self.def(b.def).filter(|bd| b.pos.d2(&o.pos) <= bd.build_distance + (d.xsize.max(d.zsize) * 8) as f32))
                    .map(|bd| bd.build_speed).sum::<f32>() * e_cover;
                let left = (1.0 - o.progress).max(0.0) * d.build_time;
                (energy_rate(d, g), if bp > 0.0 { left / bp } else { f32::INFINITY })
            }).collect(),
            e_upkeep, e_build: (dem_e - e_upkeep).max(e_build), m_full,
        }
    }

    /// Our economy as it stands, for `sim::State::run`: the stores, what stands makes and draws, and every job under way
    /// as a flow - a builder's from the moment it reaches its site, until its frame is paid; a producing lab's all along.
    pub fn sim_state(&self, g: &Game, eco: &Eco) -> super::sim::State {
        let mut flows = vec![];
        // what each builder works on, from the engine's own order queue (its first order: a build, a repair, a guard),
        // else the job we recorded. The record drifts from the queue: at rs262 19:05 a Construction Bot recorded on a
        // building at (2184,1480) was putting up the Advanced Bot Lab at (2120,1592) ordered at 17:44 (14.5 m/s the model
        // never saw), and both Construction Turrets, guarding the lab since 9:06, were recorded idle (deep capture
        // `d_queue`). A lab's own production is read from its order (`fac_order`) below
        let mut jobs: BTreeMap<i32, Job> = BTreeMap::new();
        for o in self.world.own.values().filter(|o| o.done) {
            if !self
                .def(o.def)
                .is_some_and(|d| d.build_speed > 0.0 && !d.factory)
            {
                continue;
            }
            let first = g.unit_orders(o.id).into_iter().next();
            let job = match first {
                Some((c, p)) if c < 0 && p.len() >= 3 => Job::Build {
                    def: -c,
                    pos: Vec3 {
                        x: p[0],
                        y: p[1],
                        z: p[2],
                    },
                },
                Some((c, p))
                    if (c == crate::game::CMD_REPAIR || c == crate::game::CMD_GUARD)
                        && p.len() == 1 =>
                {
                    Job::Assist(p[0] as i32)
                }
                _ => o.job.clone(),
            };
            jobs.insert(o.id, job);
        }
        // build power on each frame: every builder ordered to it, walking or there (they finish it together)
        let mut bp_on: BTreeMap<(i32, i32, i32), f32> = BTreeMap::new();
        // the job an assisting builder helps: a lab's unit (`None`: the lab draws all along), a building another builder
        // puts up, a frame left standing; with the frame's key, to share its finish with every builder on it
        let helps = |t: i32| -> Option<Helped> {
            let h = self.world.own.get(&t)?;
            let hd = self.def(h.def)?;
            if hd.factory && h.done {
                let u = self.fac_order.get(&t).and_then(|&(_, u, _)| self.def(u))?;
                Some((u, None, h.pos, hd))
            } else if let Some(Job::Build { def, pos }) = jobs.get(&t).cloned() {
                Some((
                    self.def(def)?,
                    Some((def, pos.x as i32, pos.z as i32)),
                    pos,
                    hd,
                ))
            } else if !h.done {
                Some((hd, Some((h.def, h.pos.x as i32, h.pos.z as i32)), h.pos, hd))
            } else {
                None
            }
        };
        for o in self.world.own.values().filter(|o| o.done) {
            let (Some(d), Some(job)) = (self.def(o.def), jobs.get(&o.id)) else {
                continue;
            };
            match job {
                Job::Build { def, pos } => {
                    *bp_on.entry((*def, pos.x as i32, pos.z as i32)).or_default() += d.build_speed;
                }
                Job::Assist(t) => {
                    if let Some((_, Some(k), _, _)) = helps(*t) {
                        *bp_on.entry(k).or_default() += d.build_speed;
                    }
                }
                _ => {}
            }
        }
        // every assisting builder draws its own build power at the rate of the job it helps, once there. Left out, the
        // model's draw was 8.9 m/s against an engine pull of 47.9 (rs262 10:25: the commander, two Construction Bots and a
        // Construction Turret on the lab's Hammer) and over whole games it read 43% (rs262) and 46% (rs259) of the metal
        // pull, half the energy pull (scratchpad comp: `[ANV-SIM] now flows` against `d_res` pull)
        for o in self.world.own.values().filter(|o| o.done) {
            let (Some(Job::Assist(t)), Some(d)) = (jobs.get(&o.id), self.def(o.def)) else {
                continue;
            };
            let Some((b, key, pos, hd)) = helps(*t).filter(|x| x.0.build_time > 0.0) else {
                continue;
            };
            let reach = d.build_distance + (hd.xsize.max(hd.zsize) * 8) as f32 / 2.0;
            let start = if d.speed > 0.0 {
                (o.pos.d2(&pos) - reach).max(0.0) / d.speed
            } else if o.pos.d2(&pos) <= reach {
                0.0
            } else {
                continue;
            };
            let bt = b.build_time;
            match key {
                None => flows.push(super::sim::Flow {
                    start,
                    m: d.build_speed * b.cost_m / bt,
                    e: d.build_speed * b.cost_e / bt,
                    left: f32::INFINITY,
                    gives_m: 0.0,
                    gives_e: 0.0,
                    then_m: 0.0,
                    then_e: 0.0,
                }),
                Some(k) => {
                    let foot = (b.xsize.max(b.zsize) * 8) as f32;
                    let at = Vec3 {
                        x: k.1 as f32,
                        y: pos.y,
                        z: k.2 as f32,
                    };
                    let done_part = self
                        .world
                        .own
                        .values()
                        .find(|q| !q.done && q.def == k.0 && q.pos.d2(&at) <= foot)
                        .map_or(0.0, |q| q.progress);
                    let bp = bp_on.get(&k).copied().unwrap_or(d.build_speed);
                    let mut f = self.job_flow(g, d.build_speed, bp, b, at, start, done_part);
                    // the income and the lab's own draw it gives once up are the builder's that put it there
                    f.gives_m = 0.0;
                    f.gives_e = 0.0;
                    f.then_m = 0.0;
                    f.then_e = 0.0;
                    flows.push(f);
                }
            }
        }
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if d.factory {
                if let Some(u) = self
                    .fac_order
                    .get(&o.id)
                    .and_then(|&(_, u, _)| self.def(u))
                    .filter(|u| u.build_time > 0.0)
                {
                    flows.push(super::sim::Flow {
                        start: 0.0,
                        m: d.build_speed * u.cost_m / u.build_time,
                        e: d.build_speed * u.cost_e / u.build_time,
                        left: f32::INFINITY,
                        gives_m: 0.0,
                        gives_e: 0.0,
                        then_m: 0.0,
                        then_e: 0.0,
                    });
                }
                continue;
            }
            let Some(Job::Build { def, pos }) = jobs.get(&o.id) else {
                continue;
            };
            let (def, pos) = (*def, *pos);
            let Some(b) = self.def(def).filter(|b| b.build_time > 0.0) else {
                continue;
            };
            let foot = (b.xsize.max(b.zsize) * 8) as f32;
            // the walk: straight-line, less the reach (the path query is kept for the choices; a sixth of the walks
            // here are under a few seconds)
            let start = if d.speed > 0.0 {
                (o.pos.d2(&pos) - d.build_distance - foot / 2.0).max(0.0) / d.speed
            } else {
                0.0
            };
            let done_part = self
                .world
                .own
                .values()
                .find(|q| !q.done && q.def == def && q.pos.d2(&pos) <= foot)
                .map_or(0.0, |q| q.progress);
            let bp = bp_on
                .get(&(def, pos.x as i32, pos.z as i32))
                .copied()
                .unwrap_or(d.build_speed)
                .max(f32::EPSILON);
            flows.push(self.job_flow(g, d.build_speed, bp, b, pos, start, done_part));
        }
        let conv_e: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter_map(|d| {
                d.param("energyconv_capacity")
                    .and_then(|v| v.parse::<f32>().ok())
            })
            .sum();
        // what stands makes: the engine's measure, or, before it has measured anything (frame 0), the sum from the unit
        // facts - read as 0, every plan at f=0 ran on the starting stores alone and a plan without an energy job early
        // stalled for good (rs147 f=0: `mex@1976,1272:got=4275[19,-,-,...]`, the commander's own 2 metal and 30 energy
        // a second missing)
        let e_full: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| energy_rate(d, g) + d.upkeep_e.max(0.0))
            .sum();
        let measured = g.income(g.res_m) > 0.0 || g.income(g.res_e) > 0.0;
        let (m_make, e_make) = if measured {
            (g.income(g.res_m), g.income(g.res_e))
        } else {
            (eco.m_full, e_full)
        };
        super::sim::State {
            m: eco.m_cur,
            e: eco.e_cur,
            m_sto: eco.m_sto,
            e_sto: eco.e_sto,
            m_make,
            e_make,
            e_upkeep: eco.e_upkeep,
            conv_e,
            conv_m_per_e: 1.0 / self.defs.e_per_m,
            // the gadget's level; a game without it has no gadget running them on a level (any stock then)
            conv_level: g.team_param("mmLevel", 0.0).clamp(0.0, 1.0),
            flows,
        }
    }

    /// One builder's job as a flow: it draws at the builder's own power `own_bp` per its def, and takes `bp` (every
    /// builder on the frame) to finish what is left; once up it gives what it makes, and a lab then produces at its draw
    #[allow(clippy::too_many_arguments)]
    pub fn job_flow(
        &self,
        g: &Game,
        own_bp: f32,
        bp: f32,
        b: &Def,
        pos: Vec3,
        start: f32,
        done_part: f32,
    ) -> super::sim::Flow {
        let foot = (b.xsize.max(b.zsize) * 8) as f32;
        let left = (1.0 - done_part).max(0.0) * b.build_time / bp.max(f32::EPSILON);
        let gives_m = if b.extracts > 0.0 {
            b.extracts
                * self
                    .spots
                    .iter()
                    .filter(|s| s.pos.d2(&pos) <= foot)
                    .map(|s| s.metal)
                    .fold(0.0, f32::max)
        } else {
            b.make_m
        };
        // a converter's draw is its conversion (conv_e), not upkeep; a lab, once up, produces at its draw
        let gives_e = if b.param("energyconv_capacity").is_some() {
            0.0
        } else {
            energy_rate(b, g)
        };
        let (then_m, then_e) = if b.factory {
            self.lab_draw(b)
        } else {
            (0.0, 0.0)
        };
        let bt = b.build_time.max(f32::EPSILON);
        super::sim::Flow {
            start,
            m: own_bp * b.cost_m / bt,
            e: own_bp * b.cost_e / bt,
            left,
            gives_m,
            gives_e,
            then_m,
            then_e,
        }
    }

    /// Seconds a builder of build power `bp` needs to finish `d`. Short of a resource, the engine feeds every consumer
    /// from the same income: the job joins the demand with its own draw and progresses at the share income (plus the
    /// stock, spread over the job) covers of the whole - a stall slows it, it does not stop it.
    pub fn build_secs(&self, eco: &Eco, bp: f32, d: &Def) -> f32 {
        let t = d.build_time / bp.max(f32::EPSILON);
        let pace = |inc: f32, cur: f32, dem: f32, cost: f32| -> f32 {
            let draw = cost / t.max(f32::EPSILON);
            if draw <= 0.0 {
                return 1.0;
            }
            ((inc + cur / t.max(f32::EPSILON)) / (dem + draw)).clamp(f32::EPSILON, 1.0)
        };
        let f = pace(eco.m_inc, eco.m_cur, eco.dem_m, d.cost_m)
            .min(pace(eco.e_inc, eco.e_cur, eco.dem_e, d.cost_e));
        t / f
    }

    fn travel_secs(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 {
            return if from.d2(&to) <= b.build_distance {
                0.0
            } else {
                f32::INFINITY
            };
        }
        // a site a builder of this move type walked at and never came closer to is not reached by walking there
        if self
            .no_reach
            .iter()
            .any(|(pt, p)| *pt == b.path_type && p.d2(&to) <= b.build_distance)
        {
            return f32::INFINITY;
        }
        // a flyer has no move type and goes straight; the engine's path query dereferences the move type unchecked
        // not timed per call: the engine's part is timed where it is asked (`path_len`: `path`, `q:path_length`), and
        // a clock read and a map entry on each of ~1.2 million cached answers a minute cost more than the answer
        // (vfy280 replayed, 0:00-1:00: `travel=803/1207474`); the caller's own timer (`order`, `lab`...) holds the rest
        let l = if b.path_type < 0 {
            from.d2(&to)
        } else {
            self.path_len(g, b.path_type, from, to, b.build_distance)
                .unwrap_or(from.d2(&to))
        };
        (l - b.build_distance).max(0.0) / b.speed
    }

    /// `travel_secs` along the straight line: never longer than the path, so never more than `travel_secs` (no engine
    /// query; a builder that doesn't move, a flyer and a site it walked at and never reached read as there)
    fn travel_line_secs(&self, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 {
            return if from.d2(&to) <= b.build_distance {
                0.0
            } else {
                f32::INFINITY
            };
        }
        (from.d2(&to) - b.build_distance).max(0.0) / b.speed
    }

    /// A spot is open when no extractor stands on it (ours or one remembered of theirs) and no builder claimed it.
    /// The engine pathfinder's length, asked once per query until the builder's pick ends or a building of either side
    /// goes up or comes down
    /// (`forget_ground`: only the ground changes a path) and timed (`[ANV-TIME] jobs: path=` the queries that reached
    /// the engine). A query that reaches the engine is a look a pick counts (`may_miss`): a builder's order asked for
    /// the walk between every two of its jobs, n^2 queries in one frame (rs273 Glitters 24:00: f=43164 `order` 1315 ms,
    /// 16710 path queries), so a pick past its share stops and goes on next frame with the paths it already has. Kept
    /// for one update only, the paths a cut pick had found were gone before it went on
    pub fn path_len(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<f32> {
        // the walk from the ground read once (`start::walk_len`, the engine's path estimator's blocks), as a player reads
        // the map: no engine question. Asked of the engine, the walks were a fifth of the AI's time in an 8v8 and grew
        // with it - each answer ~1 ms at 10:00 and ~2 ms at 35:00 as the pathfinder filled, 16 AIs asking (rs279
        // `[ANV-TIME]` summed: `path` 84 s a game minute at 10:00, 140 s at 35:00; `path@cv.full` 42 -> 91 s on the same
        // ~45k walks). Against the engine's own 854,250 answers on rs275: median 4% under, 79% within 10%, over 4000
        // elmos 98% within -15%..+14% (`ground_check --coarse --block 16`). Its 48,399 walks the engine had no way for
        // are walks to a point no walker stands on (goal 0 into a base, ~1,190 each to 8 points), which the model walks to
        // the ground beside. A move type the ground doesn't know (a flyer has none) asks the engine as before
        if super::start::ground_of(self, g).knows(pt) {
            // a field not kept is work (~0.25 ms, rs275: 7,117 in 1,958 ms with the pieces), a look the pick counts as
            // it counted the engine's walk: past its share the pick stops and goes on next frame (`may_miss`)
            if !super::start::walk_kept(self, pt, to) && !self.may_miss(super::FIELD) {
                return None;
            }
            return super::start::walk_len(self, g, pt, from, to, goal);
        }
        let key = (
            pt,
            from.x as i32,
            from.z as i32,
            to.x as i32,
            to.z as i32,
            goal as i32,
        );
        // a walk is a fact of the ground, kept until a building can have turned it (`forget_ground`), as a player
        // remembers how far things are on the map. Emptied at every pick's end, 99% of the paths the builders asked were
        // the answer they had a moment before (vfy279 replayed, 1:00-2:00: `path length@travel` 14406 of 14548); kept
        // two updates, the start's walks (93k at f=0) were asked again as the commander went over them (35239 of 37235
        // in the first minute). Bounded by the walks in use: once it holds twice what it held after its last trim, what
        // the last update didn't ask is let go (anything that grows without limit is unacceptable: owner, 2026-12-02)
        let now = self.period();
        {
            let mut c = self.path_cache.borrow_mut();
            if c.0 != now {
                let base = self.path_base.get();
                if base == 0 {
                    self.path_base.set(c.1.len());
                } else if c.1.len() > 2 * base {
                    c.1.retain(|_, v| v.1 >= now - 1);
                    self.path_base.set(c.1.len().max(1));
                }
                c.0 = now;
            }
            if let Some(v) = c.1.get_mut(&key) {
                v.1 = now;
                return v.0;
            }
        }
        if !self.may_miss(WALK) {
            return None;
        }
        let t = std::time::Instant::now();
        let l = g.path_length(pt, from, to, goal);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry("path").or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
        drop(m);
        self.asked("path", ms);
        self.path_cache.borrow_mut().1.insert(key, (l, now));
        l
    }

    /// A walk's course, its waypoints (`Game::path_points`): a fact of the ground like its length (`path_len`), kept and
    /// let go by the same rules. Asked anew at each look, the builders' risk on the way (`com_risk`, `route_fire`) asked
    /// the same courses again (rs275 replayed, 23:00: `path waypoint@jobs` 119,403 of 149,862 the answer they had)
    pub fn walk_route(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Vec<Vec3> {
        let key = (pt, from.x as i32, from.z as i32, to.x as i32, to.z as i32, goal as i32);
        let now = self.period();
        {
            let mut c = self.walk_routes.borrow_mut();
            if c.0 != now {
                let base = self.walk_routes_base.get();
                if base == 0 {
                    self.walk_routes_base.set(c.1.len());
                } else if c.1.len() > 2 * base {
                    c.1.retain(|_, v| v.1 >= now - 1);
                    self.walk_routes_base.set(c.1.len().max(1));
                }
                c.0 = now;
            }
            if let Some(v) = c.1.get_mut(&key) {
                v.1 = now;
                return v.0.clone();
            }
        }
        // the course over the ground read once, as its length (`start::walk_way`): no engine question; a field not kept is
        // the pick's work as for a length (`FIELD`)
        if super::start::ground_of(self, g).knows(pt) {
            if !super::start::walk_kept(self, pt, to) && !self.may_miss(super::FIELD) {
                return Vec::new();
            }
            let r = super::start::walk_way(self, g, pt, from, to, goal).unwrap_or_default();
            self.walk_routes.borrow_mut().1.insert(key, (r.clone(), now));
            return r;
        }
        // an engine walk, counted as the pick's like a walk's length (`path_len`): uncounted, a frame of a builder's pick
        // took 24 ms of courses after its budget was spent (rs275 replayed, 22:00: `after=24/1`, 43 ms). Refused, the pick
        // is cut (`miss_over`) and its jobs thrown away; nothing is kept
        if !self.may_miss(WALK) {
            return Vec::new();
        }
        let r = g.path_points(pt, from, to, goal);
        self.walk_routes.borrow_mut().1.insert(key, (r.clone(), now));
        r
    }

    /// The largest half-diagonal of a building any side can put up (`footprint_half`): how near another footprint a
    /// site's answer can be changed by it
    pub fn site_half(&self) -> f32 {
        if let Some(&h) = self.pt_halves.borrow().get(&i32::MIN) {
            return h;
        }
        let h = self.defs.all.iter().filter(|d| !d.mobile).map(footprint_half).fold(0.0, f32::max);
        self.pt_halves.borrow_mut().insert(i32::MIN, h);
        h
    }

    /// The enemy buildings seen for the first time since the last read change the ground under them: the build answers
    /// and the walks about them are let go
    pub fn ground_seen(&mut self, g: &Game) {
        for (_, def, at) in std::mem::take(&mut self.world.first_seen) {
            if let Some(d) = self.def(def).filter(|d| !d.mobile).cloned() {
                g.forget_sites(at, footprint_half(&d) + self.site_half());
                self.forget_ground(at, &d, None, false);
            }
        }
    }

    /// The largest half-diagonal of a walker of move type `pt` (`footprint_half`): how near a building a path of that
    /// move type runs
    pub fn pt_half(&self, pt: i32) -> f32 {
        if let Some(&h) = self.pt_halves.borrow().get(&pt) {
            return h;
        }
        let h = self.defs.all.iter().filter(|d| d.mobile && d.path_type == pt).map(footprint_half).fold(0.0, f32::max);
        self.pt_halves.borrow_mut().insert(pt, h);
        h
    }

    /// The engine's path for a walker of move type `pt` (and half-diagonal `half`) from `from` to `to`, kept by its end
    /// until the ground under it changes (`forget_ground`). An army that has walked on along a kept path is on it at the
    /// path's own resolution (within one of its steps): the rest of the path from there is its route, so the engine is
    /// asked again only when the army stands off it. Asked fresh at every army tick for every target with a tower about,
    /// 530k waypoints a game minute (rs274 21:00, `q:path_waypoint@att.path`)
    ///
    /// A target keeps one route for each body that walks to it (#121): a tick's passes weigh it from the whole army and
    /// from what is left after each intercept, each body from its own middle. One route a target, each pass took the
    /// last pass's route away and asked the engine again (rs275 replayed 18:00: `q:path_init@att.path=4213/25595` ms/calls
    /// a game minute, ~9 routes an army pass). A route no pass of this tick or the last walked on is let go: they are
    /// bounded by the passes of a tick, not by the game
    ///
    /// `spread` is how far the body's members stand from its middle: they walk anywhere within it, so a route that far
    /// from the middle is still the body's walk. Held to the path's own step, a member joining from the lab moved the
    /// middle off and the engine was asked again (rs275 replayed 25:00: `q:path_init@army.route=8340/38615`)
    ///
    /// `goal` is how near the target the walk ends: no walker stands on the target's own ground. Asked to its middle, the
    /// square under a building is never reached and the engine searched the ground around it before giving up: routes
    /// cost 0.218 ms each over the game but 0.43 ms in the army's frame over budget (rs275, f=32451: 63 routes, 28 ms),
    /// and the lab-door walks asked the same way cost 5-6 ms against 1 ms for a builder's walk as long
    #[allow(clippy::too_many_arguments)]
    pub fn army_route(&self, g: &Game, pt: i32, half: f32, spread: f32, from: Vec3, to: Vec3, goal: f32) -> Vec<Vec3> {
        let key = (pt, to.x as i32, to.z as i32);
        let (prev, _) = self.army_ticks.get();
        let mut cache = self.route_cache.borrow_mut();
        let routes = cache.entry(key).or_default();
        routes.retain(|r| r.2 >= prev);
        for r in routes.iter_mut() {
            // a walk the engine found none for, from where the body stood: none again while the ground is as it was
            if r.1.len() < 2 {
                if r.1.first().is_some_and(|p| p.d2(&from) <= spread.max(half)) {
                    r.2 = g.frame;
                    return Vec::new();
                }
                continue;
            }
            let (near, step) = path_near(&r.1, from);
            if near <= step.max(spread) {
                r.2 = g.frame;
                let r = &r.1;
                let i = r
                    .windows(2)
                    .enumerate()
                    .min_by(|a, b| {
                        seg_d(from, a.1[0], a.1[1]).total_cmp(&seg_d(from, b.1[0], b.1[1]))
                    })
                    .map_or(0, |(i, _)| i);
                let mut out = vec![from];
                out.extend_from_slice(&r[i + 1..]);
                return out;
            }
        }
        drop(cache);
        // the walk over the ground model, as the builders' (`start::walk_way`): the field to the target is kept while in
        // use, so every body walking to it reads its course from that one field. Asked of the engine, each route was a
        // search of its own: 32 routes took 23 ms of one army frame (rs275 replayed 21:00, `army.route=23/32`)
        let known = super::start::ground_of(self, g).knows(pt);
        let made = !known || !super::start::walk_kept(self, pt, to);
        let t = std::time::Instant::now();
        // a move type the ground model doesn't know walks as the engine finds it
        let r = if known {
            super::start::walk_way(self, g, pt, from, to, goal).unwrap_or_default()
        } else {
            g.path_points(pt, from, to, goal)
        };
        self.asked("route", t.elapsed().as_secs_f64() * 1000.0);
        // charged to the army's frame in passes (`army_share`): a field made at what a field costs (`LOOK_MS[FIELD]`), a
        // course read from a kept one as a pass. Folded into a pass's 0.188 ms, one army frame of 33 passes took 33 ms
        // (rs275 replayed, f=40042) and its routes went uncounted
        let cost = match (known, made) {
            (false, _) => super::LOOK_MS[WALK],
            (true, true) => super::LOOK_MS[FIELD],
            (true, false) => super::ARMY_MS,
        };
        self.army_looks.set(self.army_looks.get() + (cost / super::ARMY_MS).ceil() as i64);
        // a walk with none found is kept too, as where it was asked from: 232,478 of 350,000 routes asked were to ends with
        // no walk, never kept and asked again every pass (rs275 replayed to 24:15; 57 routes let go by the ground and 330
        // by the tick in all)
        let kept = if r.len() >= 2 { r.clone() } else { vec![from] };
        self.route_cache.borrow_mut().entry(key).or_default().push((half, kept, g.frame));
        r
    }

    /// An engine query of `kind` that took `ms`, counted under the timed part that asked it (the innermost
    /// `TimeOnDrop`): the jobs line's `path@lab.site=` says which decision spends the engine's time (rs266 live:
    /// `path=41517/156479`, 311 a builder pick, and no line said whose)
    pub fn asked(&self, kind: &'static str, ms: f64) {
        let who = self.scope.borrow().last().copied().unwrap_or("-");
        let mut a = self.asked_by.borrow_mut();
        let e = a.entry((kind, who)).or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
    }

    pub fn spot_open(&self, g: &Game, s: &super::Spot, mex: i32) -> bool {
        self.spot_open_in(g, s, mex, &self.extractors())
    }

    /// The extractors standing or framed: ours (where, kind, finished) and theirs, in the world's order. What
    /// `spot_open` and the upgrade jobs look for at each spot, gathered once a job search instead of a walk over every
    /// unit at every spot (rs265 decide 20:00: `mex=1933` ms a game minute, of which the spots' own value took 567)
    pub fn extractors(&self) -> Extractors {
        let is_mex = |def: i32| self.def(def).is_some_and(|d| d.is_mex());
        Extractors {
            ours: self
                .world
                .own
                .values()
                .filter(|o| is_mex(o.def))
                .map(|o| (o.pos, o.def, o.done))
                .collect(),
            theirs: self
                .world
                .enemies
                .values()
                .filter(|e| is_mex(e.def))
                .map(|e| e.pos)
                .collect(),
        }
    }

    /// `spot_open` against the extractors `x` (`extractors`)
    pub fn spot_open_in(&self, g: &Game, s: &super::Spot, mex: i32, x: &Extractors) -> bool {
        let r = self
            .def(mex)
            .map(|d| (d.xsize.max(d.zsize) * 8) as f32)
            .unwrap_or(0.0)
            .max(g.extractor_radius());
        let taken =
            |p: &Vec3, def: i32| self.def(def).is_some_and(|d| d.is_mex()) && p.d2(&s.pos) < r;
        !x.ours.iter().any(|o| o.0.d2(&s.pos) < r)
            && !x.theirs.iter().any(|p| p.d2(&s.pos) < r)
            && !self.claims.iter().any(|c| taken(&c.1, c.0))
            && !self.theirs_unseen(g, s.pos)
            && g.can_build_at(mex, s.pos, 0)
    }

    /// A spot in their start box that their commander could have reached and put an extractor on by now, and that none
    /// of ours sees free this moment: a player takes it as theirs - the opponent's start metal is the first thing it
    /// builds (rs119: from 3:28 to 5:27 our builders' top pick was `armmex@32,1952`, BARb's start spot, `held=0.00`,
    /// 65 picks; three Construction Bots died on the way and constructors fell from 6 to 2)
    pub fn theirs_unseen(&self, g: &Game, at: Vec3) -> bool {
        let Some(r) = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r)
        else {
            return false;
        };
        if at.x < r.x0 || at.x > r.x1 || at.z < r.z0 || at.z > r.z1 {
            return false;
        }
        let Some(c) = self.def(self.their_com) else {
            return false;
        };
        // their extractor: the quickest one their commander builds
        let build = c
            .options
            .iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| d.is_mex())
            .map(|d| d.build_time / c.build_speed.max(f32::EPSILON))
            .fold(f32::INFINITY, f32::min);
        let walk =
            (self.enemy_home.d2(&at) - c.build_distance).max(0.0) / c.speed.max(f32::EPSILON);
        if g.frame as f32 / FPS < walk + build {
            return false;
        }
        !self
            .world
            .own
            .values()
            .any(|o| self.def(o.def).is_some_and(|d| o.pos.d2(&at) <= d.los))
    }

    pub(crate) fn facing_to(&self, p: Vec3) -> i32 {
        // the engine's facings: 0 south (+z), 1 east (+x), 2 north, 3 west; a lab's exit faces the enemy
        let d = self.enemy_home.sub(&p);
        if d.x.abs() > d.z.abs() {
            if d.x > 0.0 {
                1
            } else {
                3
            }
        } else if d.z > 0.0 {
            0
        } else {
            2
        }
    }

    /// Space left between buildings: the half footprint of the largest ground unit our labs make, so they pass - the labs
    /// we have, not every lab a builder could build (rs116: a lab two steps away set the gap for every Solar, Wind and
    /// Converter, and from 7:46 none had a site, `nosite=armfmkr,armmakr,armsolar,armtide,armwin`)
    pub(crate) fn spacing(&self) -> i32 {
        let biggest = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.factory)
            .flat_map(|l| l.options.iter())
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && !d.flies)
            .map(|d| d.xsize.max(d.zsize))
            .max()
            .unwrap_or(0);
        (biggest + 1) / 2
    }

    /// Whether an enemy tower we have seen (still standing as far as we know) reaches `p` against `u`.
    /// Where a raider of reach `r` stands to hit `target`: the first point of its way in (`path`, from their base) within
    /// its reach of the target, or with no way known, the target moved by its reach toward their base. A tower guards a
    /// building only if it reaches that point: the raider never has to come nearer (rs237: our Sentries at (2304,1312)
    /// and (2336,1472), 321 and 400 behind the middle extractor (1984,1280) on our side, read it covered at reach 430;
    /// Gators (reach 230) killed it from the west 6 times 2:01-11:58. The Hooked winner 1415ee6a put its Sentry at
    /// (1696,1104) at 0:39, on the raiders' side of its middle extractor (2048,1344), where they stand to fire)
    pub fn raider_stand(&self, target: Vec3, r: f32, path: Option<&[Vec3]>) -> Vec3 {
        if let Some(p) = path.and_then(|p| p.iter().find(|x| x.d2(&target) <= r)) {
            return *p;
        }
        let to = self.enemy_home.sub(&target);
        let n = to.len2();
        if n <= r {
            return self.enemy_home;
        }
        target.add(&to.scale(r / n))
    }

    /// The reach a raid fires from: its longest-reaching ground weapon (the raider stops at its own reach)
    pub fn raid_reach(&self, raid: &[(i32, f32)]) -> f32 {
        raid.iter()
            .filter_map(|&(i, _)| self.def(i))
            .map(|d| d.range_ground)
            .fold(0.0, f32::max)
    }

    pub fn tower_covers(&self, p: Vec3, u: &Def) -> bool {
        // to the building's edge, not its middle: the shot lands anywhere on its footprint (8 elmos a footprint square,
        // engine fact) (rs141 3:11-3:43: a Guard heard 442 from the Tidal sites, reach 435, `tw=0`; 11 Tidal frames killed
        // in 1-10 s each)
        let edge = if u.mobile {
            0.0
        } else {
            (u.xsize.max(u.zsize) * 4) as f32
        };
        self.world.enemies.values().any(|e| {
            self.def(e.def).is_some_and(|t| {
                !t.mobile
                    && t.is_armed()
                    && self.defs.dps(t, u) > 0.0
                    && e.pos.d2(&p)
                        <= t.range_ground
                            .max(self.world.hit_reach.get(&e.id).copied().unwrap_or(0.0))
                            + edge
            })
        })
    }

    /// What of theirs fights for `at` within `t` seconds besides the raid on our side: their towers whose reach covers it,
    /// their armed units on their side that get there in time (from where last seen), and their commander - from its last
    /// known place, or before it was seen from their start, where a player knows it stands (rs110 on Hooked: our commander
    /// sent for the extractor on BARb's own corner, `mex:armmex@32,1952 ... held=0.00 won=1.00`, their army 0 but their
    /// commander and a Guard there; it died to the Guard at 7:41 with our army 735 against 0)
    pub fn defenders(&self, at: Vec3, t: f32) -> Vec<(i32, f32)> {
        let mut out = Vec::new();
        let mut com_known = false;
        for e in self.world.enemies.values() {
            let Some(d) = self.def(e.def).filter(|d| d.is_armed() && !d.flies) else {
                continue;
            };
            // a mobile one out of our sight and radar is not where we saw it: it is in the army we place below
            if d.mobile && !(e.los || e.radar) {
                continue;
            }
            com_known |= d.commander;
            let ours = e.pos.d2(&self.home) < e.pos.d2(&self.enemy_home);
            let reach = if d.mobile {
                !ours && (e.pos.d2(&at) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON) <= t
            } else {
                e.pos.d2(&at) <= d.range_ground
            };
            if reach {
                out.push((e.def, 1.0));
            }
        }
        if !com_known {
            if let Some(c) = self.def(self.their_com) {
                if (self.enemy_home.d2(&at) - c.range_ground).max(0.0) / c.speed.max(f32::EPSILON)
                    <= t
                {
                    out.push((c.id, 1.0));
                }
            }
        }
        // and the part of their army we have not seen stands where it comes from, their base, as a player takes it: what
        // they made and we never saw is between their labs and us, not nowhere (rs112: BARb's own corner (32,1952) read
        // unguarded with only its commander and Grunts there, last seen elsewhere - `mex:armmex@32,1952 v=19322
        // held=0.00`, the commander's top pick five times, 10 Construction Bots lost in BARb's half)
        let ctx = self.enemy_ctx();
        let total: f32 = ctx
            .scaled
            .iter()
            .filter_map(|&(u, w)| self.def(u).map(|d| w * d.cost_m))
            .sum();
        if ctx.unknown_m > 0.0 && total > 0.0 {
            let share = (ctx.unknown_m / total).min(1.0);
            for &(u, w) in &ctx.scaled {
                let Some(d) = self.def(u).filter(|d| !d.flies) else {
                    continue;
                };
                if (self.enemy_home.d2(&at) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON)
                    <= t
                {
                    out.push((u, w * share));
                }
            }
        }
        out
    }

    /// When their first ground fighter can be out, in seconds of the game: the quickest lab a commander builds, then
    /// their quickest ground fighter from it (the clock tells a player as much; our commander's options and build power
    /// stand for theirs). A build runs only as fast as its energy comes: the lab draws its energy cost over its build,
    /// and past the energy the game starts us with, a commander's own make pays it - unless it puts up energy first, which
    /// is what a player does and takes as long: the lab done no sooner than its energy beyond the start is made. Charged
    /// build time alone it read 0:24, every spot raided from 1:00 on (rs168 raid_check: 119-221 metal at the middle at
    /// 1:00-1:30 against 0-26); BARb's lab stood at 1:04-1:20 after an extractor and three Solars, its first fighter at
    /// 1:20-1:28 (rs167-rs169 deep capture). That is the soonest the game allows, not when a player has it: the
    /// starting store pays for a lab at 0:25 and leaves the commander no income, and no player does it (rs170: `ready=25`,
    /// every spot raided from 0:25, four Sentries before the lab at 4:05; BARb's lab at 1:14). A player reads the
    /// opponent's opening by their own: they face the same choice, so their lab stands no sooner than our best order puts
    /// ours (`plan_lab`, the order search), and their first fighter one build after it.
    pub fn their_first(&self) -> f32 {
        self.their_first_physical().max(
            self.plan_lab
                .get()
                .map_or(0.0, |lab| lab + self.their_unit_secs()),
        )
    }

    /// Their quickest ground fighter's build time at their quickest lab.
    fn their_unit_secs(&self) -> f32 {
        let Some(c) = self.def(self.their_com).or_else(|| self.def(self.our_com)) else {
            return 0.0;
        };
        c.options
            .iter()
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| d.build_time / l.build_speed.max(f32::EPSILON))
            })
            .fold(f32::MAX, f32::min)
    }

    /// The soonest their lab and first fighter can be, by build time and the energy beyond the start alone.
    fn their_first_physical(&self) -> f32 {
        let unit = |l: &Def| {
            self.their_t1
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                .map(|d| d.build_time / l.build_speed.max(f32::EPSILON))
                .fold(f32::MAX, f32::min)
        };
        self.def(self.their_com)
            .or_else(|| self.def(self.our_com))
            .map(|c| {
                c.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory && l.build_speed > 0.0)
                    .map(|l| {
                        let built = l.build_time / c.build_speed.max(f32::EPSILON);
                        let paid = (l.cost_e - self.start_e).max(0.0) / c.make_e.max(f32::EPSILON);
                        built.max(paid) + unit(l)
                    })
                    .fold(f32::MAX, f32::min)
            })
            .unwrap_or(0.0)
    }

    /// The raid that can stand at `at` within `t` seconds: every fighter of theirs that can be there by then, and what
    /// it is. Checked against the truth by tools/raid_check.py on the `[ANV-RAID]` line (owner, 2026-12-01: "nothing is
    /// to be left unmodelled, always have feedback"); rs167 set the parts:
    /// - each armed ground unit of theirs we know of, by its walk from where it was last seen less the ground it may
    ///   have covered since. Their commander too, from their start while never seen (building there until then): it is their
    ///   strongest unit early and it walks (rs167: their commander on our half from 3:00, `c` in raid_check, killed the second Bot Lab at 5:09;
    ///   counted only while in sight, the model read our commander alone as winning every spot back, `won=1.00`);
    /// - what their labs have made and we haven't seen, on the game clock: a lab up and its first fighter out `first`
    ///   seconds into the game (spot_hold's clock, a player's too), then fighter metal as fast as the lab's build power
    ///   and their metal (theirs taken as ours while unseen, the horizon's premise) let it, less the fighters we know of
    ///   and those we killed. Counted from now instead, every forecast began again at none (rs167 `[ANV-RAID]` 1:00-4:30:
    ///   `+0:0.0` each time with one or two of theirs on our half);
    /// - made as the kinds of fighter we have seen them make, the fastest while none is seen. As the fastest always, the
    ///   metal was right and the count three times too high, scouts our commander beats (rs167: forecast 15.6 by +120 s,
    ///   five 120-metal fighters in truth).
    pub fn raid_by(&self, g: &Game, at: Vec3, t: f32, first: f32) -> Vec<(i32, f32)> {
        let now = seconds(g.frame);
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        let walk_to = |d: &Def, from: Vec3, unsure: f32| {
            (from.d2(&at) - d.range_ground - unsure).max(0.0) / d.speed.max(f32::EPSILON)
        };
        let mut out: Vec<(i32, f32)> = Vec::new();
        // each known enemy's walk here doesn't depend on the time asked: worked out once a frame and place
        // (`raid_by_base`), only compared with `t` at each call
        let key = (at.x.to_bits(), at.z.to_bits());
        let kept = {
            let mut c = self.raid_by_base.borrow_mut();
            if c.0 != g.frame {
                *c = (g.frame, Default::default());
            }
            c.1.get(&key).cloned()
        };
        let base = match kept {
            Some(b) => b,
            None => {
                let mut walks: Vec<(i32, f32)> = Vec::new();
                let mut known_m = 0.0;
                let mut kinds: Vec<(i32, f32)> = Vec::new();
                let mut com_known = false;
                for e in self.world.enemies.values() {
                    let Some(d) = self
                        .def(e.def)
                        .filter(|d| d.mobile && d.is_armed() && (!d.builder || d.commander) && !d.flies)
                    else {
                        continue;
                    };
                    com_known |= d.commander;
                    if !d.commander {
                        known_m += d.cost_m;
                        match kinds.iter_mut().find(|k| k.0 == d.id) {
                            Some(k) => k.1 += 1.0,
                            None => kinds.push((d.id, 1.0)),
                        }
                    }
                    walks.push((e.def, walk_to(d, e.pos, e.uncertainty(&self.defs, g.frame, fastest))));
                }
                let b = std::rc::Rc::new((walks, known_m, kinds, com_known));
                self.raid_by_base.borrow_mut().1.insert(key, b.clone());
                b
            }
        };
        for &(def, w) in &base.0 {
            if w <= t {
                out.push((def, 1.0));
            }
        }
        let (known_m, mut kinds, com_known) = (base.1, base.2.clone(), base.3);
        if !com_known {
            if let Some(c) = self.def(self.their_com) {
                // never seen: at their start now, building there (a commander builds its base first) and walking from
                // there. Walking since the game began, it stood at every spot by the time a raid did and no spot was
                // held (rs169 decide: `armck=-0.192` at 1:16); raid_check had it forecast and not there 15-17 times in a
                // game against 4 times there (rs167, rs168)
                // - and building its base means walking its route, place to place (their_com_route, as the start reads
                // it): from home straight at every site we weigh, their commander stood at the pond by 0:30 and every
                // Tidal there read as lost (rs224 f=630: `energy:armtide@1576,1016 [frame_risk=270 won=0.00]`,
                // `[ANV-RAID] +30:1.0/26c` - the `c` their commander), so the commander built a Radar and the lab at home
                // while the start had been chosen for the pond; in truth BARb's commander built at its corner start
                // planned again only once their base is read past their commander's build reach from where it was
                // planned: a start within its reach builds what that one would (start.rs `grid`). Planned again at every
                // move of the base's estimate (a lab's centroid, buildings weighed by cost), it was ~9500 path queries
                // on one frame (rs273 replayed 9:22: `path=38/9488`, `path@walk_s=146528` in the 10:00 minute)
                let stale = self
                    .their_route
                    .borrow()
                    .as_ref()
                    .is_none_or(|r| r.0.d2(&self.enemy_home) > c.build_distance);
                if stale {
                    let r = self.their_com_route(g, self.enemy_home);
                    *self.their_route.borrow_mut() = Some((self.enemy_home, r));
                }
                let route = self.their_route.borrow();
                let route = route.as_ref().map_or(&[][..], |r| &r.1[..]);
                let when = now + t;
                let there = match route.iter().position(|r| r.1 > when) {
                    // still on its route: building at its last place, or walking to the next
                    Some(k) => {
                        let last = if k == 0 {
                            self.enemy_home
                        } else {
                            route[k - 1].0
                        };
                        walk_to(c, last, 0.0) <= 0.0 || walk_to(c, route[k].0, 0.0) <= 0.0
                    }
                    // done with it (or none): free to walk from its last place since
                    None => match route.last() {
                        Some(&(last, done)) => walk_to(c, last, 0.0) <= when - done,
                        None => walk_to(c, self.enemy_home, 0.0) <= t,
                    },
                };
                if there {
                    out.push((c.id, 1.0));
                }
            }
        }
        // the unseen: what they make, by the kinds seen (by count) - those we killed too: counted only while alive, the
        // forecast went back to Rascals once the Grunt that showed their Bot Lab died (rs171 spectator: `corfav` expected
        // from 1:42 to the end against Grunts) - else their fastest ground fighter
        for (&id, &n) in &self.world.killed_kinds {
            if self.def(id).is_some_and(|d| !d.flies) {
                match kinds.iter_mut().find(|k| k.0 == id) {
                    Some(k) => k.1 += n,
                    None => kinds.push((id, n)),
                }
            }
        }
        if kinds.is_empty() {
            if let Some(r) = self
                .their_options()
                .into_iter()
                .filter_map(|i| self.def(i))
                .filter(|d| self.is_fighter(d) && !d.flies)
                .max_by(|a, b| a.speed.total_cmp(&b.speed))
            {
                kinds.push((r.id, 1.0));
            }
        }
        let n_k: f32 = kinds.iter().map(|k| k.1).sum::<f32>().max(f32::EPSILON);
        let mix: Vec<(&Def, f32)> = kinds
            .iter()
            .filter_map(|&(i, n)| self.def(i).map(|d| (d, n / n_k)))
            .collect();
        let unit_m: f32 = mix.iter().map(|(d, w)| w * d.cost_m).sum();
        let unit_bt: f32 = mix.iter().map(|(d, w)| w * d.build_time).sum();
        let slowest = mix
            .iter()
            .map(|(d, _)| d.speed)
            .fold(f32::INFINITY, f32::min);
        if unit_m > 0.0 && slowest.is_finite() {
            // the lab that makes it soonest: the quickest a commander puts up (our commander's options, as spot_hold reads)
            let lab_bp = self
                .def(self.our_com)
                .map(|c| {
                    c.options
                        .iter()
                        .filter_map(|&l| self.def(l))
                        .filter(|l| l.factory)
                        .map(|l| l.build_speed)
                        .fold(0.0, f32::max)
                })
                .unwrap_or(0.0);
            // fighter metal a second: the rate they have shown, the fighter metal seen and killed over the time since their
            // first could be out. Before any is seen that is none beyond the first (the one that can be out, the raid a
            // player guards against blind). Priced at the most their lab and metal can make while none was seen, the
            // forecast put 119-221 metal of raiders at the middle at 1:00-1:30 against 0-26 in truth (rs168 raid_check),
            // every spot read raided and a Construction Bot from the lab was worth less than its cost (rs169 decide:
            // `armck=-0.438` at 1:16, a Pawn made instead); and a lab bound after one was seen read 12 fighters by 2:00
            // against 2 (their lab made constructors too, rs167)
            let shown = known_m + self.world.killed_army_m;
            let one = unit_bt / lab_bp.max(f32::EPSILON);
            let rate_m = shown / (now - first).max(one);
            // - but what we have not seen is not none: a lab, once its first fighter is out, makes one build of its own
            // choice (a constructor, as ours does) and then fighters as fast as its build power and their income (ours,
            // the horizon's premise) let it. With the rate shown alone, one Rascal stood for their whole raid until a
            // unit was seen, `+120:1.0/26` at 1:25 while the army read `enemy=389`; one Pawn beat that, every second
            // fighter read `raid=55-120`, and the lab made three Construction Bots before an Incisor took the middle at
            // 2:05 (rs263 f=2550). BARb's true army 43-146 at 2:00 and 120-386 at 3:00 (rs259-rs263 `[HARNESS] stats`);
            // the full rate from `first` read 119-221 by 1:30 against 0-26 (rs168), which the one build of its own sets.
            // The lab keeps taking turns: a build of its own choice, then a fighter, its time and metal shared between the
            // two; the whole of it read 243 by 2:00 and 446 by 3:00 against BARb's 120 and 240 (rs263 decide f=1800, the
            // truth 2 metal a second of fighters on 7.2 income)
            let turns = 2.0;
            let blind_rate = (unit_m / one.max(f32::EPSILON)).min(g.income(g.res_m)) / turns;
            let blind_from = one;
            // made by the time it must leave to be here: the first at `first`, the rest at rate_m (none before the first's
            // build began - the count through the arrivals, as in the order search)
            let walk = at.d2(&self.enemy_home) / slowest.max(f32::EPSILON);
            // none before the first is out: with no rate shown, `unit_m + 0` stood the first at every spot from 0:00 whatever
            // `first` said (rs170 spectator: `held=0.00 raid=1.0` at the corner extractor at 0:00, four Sentries before
            // the lab)
            let left = now + t - walk - first;
            let made_m = if left < 0.0 {
                0.0
            } else {
                unit_m + (left * rate_m).max((left - blind_from).max(0.0) * blind_rate)
            };
            let unseen = (made_m - known_m - self.world.killed_army_m).max(0.0) / unit_m;
            for (d, w) in &mix {
                if unseen * w > 0.0 {
                    out.push((d.id, unseen * w));
                }
            }
        }
        out
    }

    /// The first raid that can stand at `at`, as every reader of a spot's risk sees it (an extractor job, its builder, a
    /// tower, the lab's constructor): when it can first be there - their raider's walk from their base once a fighter of
    /// theirs can be out (`ready`, `raider` from spot_hold), or sooner where a unit of theirs already stands near - and
    /// the raid_by force standing there then, with its health. One picture for all: the lab valued constructors against
    /// the units seen on our side (`raid_mix`) while the builders it made picked spots against raid_by, so the lab and
    /// its builders read different raids at the same spot (rs168).
    pub fn raid_first(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let arrive =
            (ready + at.d2(&self.enemy_home) / raider.max(f32::EPSILON)).min(self.foe_reach(g, at));
        self.raid_then(g, at, arrive)
    }

    /// `raid_first`, the same for every builder this frame (it reads the enemies seen, the clock and their base): asked
    /// once a site and frame, not by each builder's tower and extractor jobs again (rs265 decide 20:00:
    /// `tower.raid=4617/585933`)
    /// `spot_held` with no frame and no builder, kept for the frame: every builder weighs the same spots against the
    /// same raid (rs266 31:00: `mex.held=14036/11981` ms a game minute for 65 constructors)
    #[allow(clippy::too_many_arguments)]
    pub fn spot_held_memo(
        &self,
        at: Vec3,
        mex: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        guard: Option<&Def>,
    ) -> f32 {
        let key: super::HeldKey = (
            at.x.to_bits(),
            at.z.to_bits(),
            mex.id,
            raid.iter().map(|&(k, w)| (k, w.to_bits())).collect(),
            raid_hp.to_bits(),
            whole.to_bits(),
            guard.map_or(-1, |t| t.id),
        );
        {
            let mut c = self.held_cache.borrow_mut();
            if c.0 != self.memo_period() {
                *c = (self.memo_period(), Default::default());
            }
            if let Some(&v) = c.1.get(&key) {
                return v;
            }
        }
        if !self.may_miss(LOOK) {
            return 0.0;
        }
        let _t = TimeOnDrop::new(self, "memo.held_miss");
        let v = self.spot_held(at, mex, raid, raid_hp, whole, None, None, guard);
        if !self.miss_over.get() {
            self.held_cache.borrow_mut().1.insert(key, v);
        }
        v
    }

    /// What a spot holds for an extractor `d` put up by a builder of kind `b` this update, whoever the builder is: the
    /// towers over it, their defenders there, the raid that first comes, the share held, won back, its record, the
    /// builder's own hold, when the first raider can be there and the hold with each tower `b` can put beside it.
    /// `whole`: the share held without it (`spot_hold`)
    #[allow(clippy::too_many_arguments)]
    pub fn mex_facts_at(
        &self,
        g: &Game,
        at: Vec3,
        b: &Def,
        d: &Def,
        ready: f32,
        raider: f32,
        whole: f32,
    ) -> super::MexFacts {
        // a spot inside the reach of an enemy tower we have seen is theirs from the start: what goes up there,
        // and the builder putting it up, is under fire at once (rs068: armamex@4312,1832 by a Twin Guard, the
        // army sent to defend it lost 17 Pawns, 9 to the tower)
        let _m1 = TimeOnDrop::new(self, "mex.cover");
        let towered = self.tower_covers(at, b);
        // and where their defenders already stand (their base, their commander, a tower over it), it is never
        // safe for a moment: the raid's trip from their base is not what we meet there (rs111: Construction
        // Bots sent to BARb's own corner, `mex:armmex@32,1952 v=8925 held=0.00 won=0.62`, as if it were
        // ours until a raid walked out)
        let guarded = !self.defenders(at, 0.0).is_empty();
        drop(_m1);
        let _m2 = TimeOnDrop::new(self, "mex.held");
        // the raid as it stands when it can first be there (raid_by)
        let (raid, raid_hp, arrive) = self.raid_first_memo(g, at, ready, raider);
        let held = if towered { 0.0 } else { self.spot_held_memo(at, d, &raid, raid_hp, whole, None) };
        // a spot the raid takes is not lost for good: our army comes back to it, wins it at its share against
        // the raid and the extractor goes up again - the income runs again from then, for a second extractor's
        // cost (rs070: `mex:armmex@904,2296 v=8 [kept=8/555 held=0.00]` 1027 from our start, with nobody
        // there; extractors stopped at 11 from 8:19 while the army stood forward)
        // won back against the raid as it stands by the time we are there: it has grown meanwhile
        // (under a tower of theirs: the whole time left, read by the pick)
        let (back, won) = if towered {
            (0.0, 0.0)
        } else {
            let key = (at.x.to_bits(), at.z.to_bits(), ready.to_bits(), raider.to_bits(), held.to_bits());
            let cached = {
                let mut c = self.back_cache.borrow_mut();
                if c.0 != self.memo_period() {
                    *c = (self.memo_period(), Default::default());
                }
                c.1.get(&key).copied()
            };
            cached.unwrap_or_else(|| {
                if !self.may_miss(LOOK) {
                    return (0.0, 0.0);
                }
                let _t = TimeOnDrop::new(self, "memo.back_miss");
                let back = self.retake(at, &raid, held).0;
                let _rb = TimeOnDrop::new(self, "rt.raid_by");
                let later = self.raid_by(g, at, arrive + back, self.their_first());
                drop(_rb);
                let v = (back, self.retake(at, &later, held).1);
                if !self.miss_over.get() {
                    self.back_cache.borrow_mut().1.insert(key, v);
                }
                v
            })
        };
        drop(_m2);
        let _m3 = TimeOnDrop::new(self, "mex.life");
        let life = self.spot_life(g, at, d);
        drop(_m3);
        // or with a tower of ours beside it: a player who takes a spot the raid comes to puts a tower by it
        // within seconds (the Hooked winner 1415ee6a: extractor (1104,688) at 3:50, Sentries (944,592) and
        // (960,736) at 4:10 and 4:28; extractor (80,1952) at 7:27, Sentries (80,1840) and (144,1808) by 7:46;
        // f2b2c46a held the middle with towers at (1696-1760,1200-1408) from 2:47). Valued alone the spot read
        // lost and a tower guarded nothing until it stood, so neither went up: rs262 held one extractor for 20 of
        // 29 minutes, the best spot (1096,632) `held=0.00 won=0.11-0.18 raid=16-22` while 1415ee6a's spot was
        // the same. The pair is weighed: the extractor is held at the extractor's share until the tower
        // stands, at the share with the tower after, for the tower's metal and the part of it the raid kills
        let _m4 = TimeOnDrop::new(self, "mex.pair");
        let mut towers = Vec::new();
        if !towered && held < 1.0 && raid_hp > 0.0 {
            for t in b.options.iter().filter_map(|&i| self.def(i)).filter(|t| {
                !t.mobile && !t.factory && !t.builder && !t.is_mex() && t.is_armed() && t.range_ground > 0.0
            }) {
                towers.push((t.id, self.spot_held_memo(at, d, &raid, raid_hp, held, Some(t))));
            }
        }
        drop(_m4);
        // the builder's own hold: the extractor may be hidden from them (a Twilight, cloaked), the builder
        // putting it up is not (rs111: `mex:armamex@32,1952 v=18024 [held=1.00 won=0.64 risk=0]`, the plain
        // extractor at the same spot `held=0.00`)
        let own = if towered { 0.0 } else { self.spot_held_memo(at, b, &raid, raid_hp, whole, None) };
        // the builder is at risk too: for the part of its trip and build a raider can already be there, it
        // is lost at the enemy's share (rs038: 5 of 9 Construction Bots died at far extractors by 5:00)
        let reach = (ready + at.d2(&self.enemy_home) / raider.max(f32::EPSILON)).min(self.foe_reach(g, at));
        super::MexFacts { towered, guarded, raid, raid_hp, arrive, held, back, won, life, own, reach, towers }
    }

    pub fn raid_first_memo(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let key = (
            at.x.to_bits(),
            at.z.to_bits(),
            ready.to_bits(),
            raider.to_bits(),
        );
        {
            let mut c = self.raid_first_cache.borrow_mut();
            if c.0 != self.memo_period() {
                *c = (self.memo_period(), Default::default());
            }
            if let Some(r) = c.1.get(&key) {
                return r.clone();
            }
        }
        if !self.may_miss(LOOK) {
            return (Vec::new(), 0.0, 0.0);
        }
        let _t = TimeOnDrop::new(self, "memo.raid_miss");
        let r = self.raid_first(g, at, ready, raider);
        if !self.miss_over.get() {
            self.raid_first_cache.borrow_mut().1.insert(key, r.clone());
        }
        r
    }

    /// How a raid reaching `r_raid` comes to each of our buildings, along its raid path (`raid_paths`) where it has one:
    /// the same for every tower site, worked out once per reach until a building goes up or comes down (rs265 decide
    /// 20:00: `tower.behind_miss=1054/25710` ms, every own building's stand worked out again at each site)
    pub fn raid_ways(
        &self,
        r_raid: f32,
        path_of: &crate::det::HashMap<i32, &Vec<Vec3>>,
    ) -> std::rc::Rc<Vec<RaidWay>> {
        if let Some(w) = self.raid_way_cache.borrow().get(&r_raid.to_bits()) {
            return w.clone();
        }
        let ways: Vec<RaidWay> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).filter(|qd| !qd.mobile).map(|qd| (q, qd)))
            .map(|(q, qd)| {
                let path = path_of.get(&q.id).map(|p| p.as_slice());
                let stand = self.raider_stand(q.pos, r_raid, path);
                let walk: Vec<Vec3> = path.map_or(Vec::new(), |p| {
                    p.iter()
                        .take_while(|x| x.d2(&q.pos) > r_raid)
                        .copied()
                        .collect()
                });
                let (mut lo, mut hi) = ((stand.x, stand.z), (stand.x, stand.z));
                for x in &walk {
                    lo = (lo.0.min(x.x), lo.1.min(x.z));
                    hi = (hi.0.max(x.x), hi.1.max(x.z));
                }
                let spot = if qd.is_mex() {
                    self.spots
                        .iter()
                        .map(|s| (s.pos.d2(&q.pos), s.metal))
                        .min_by(|x, y| x.0.total_cmp(&y.0))
                        .map_or(0.0, |x| x.1)
                } else {
                    0.0
                };
                RaidWay {
                    id: q.id,
                    spot,
                    stand,
                    walk,
                    lo,
                    hi,
                }
            })
            .collect();
        let ways = std::rc::Rc::new(ways);
        self.raid_way_cache
            .borrow_mut()
            .insert(r_raid.to_bits(), ways.clone());
        ways
    }

    /// The raid_by force standing at `at` at `t` seconds from now, with its health
    pub fn raid_then(&self, g: &Game, at: Vec3, t: f32) -> (Vec<(i32, f32)>, f32, f32) {
        let raid = self.raid_by(g, at, t, self.their_first());
        let en = raid
            .iter()
            .filter_map(|&(i, k)| self.def(i).map(|d| k * d.health))
            .sum();
        (raid, en, t)
    }

    /// The way their raider walks from their base to each standing building of ours (the engine's path for its move
    /// type), by building id: the ground it must cross to reach it
    pub fn raid_paths(&self, g: &Game) -> Vec<(i32, Vec<Vec3>)> {
        let raider = self
            .raid_by(g, self.home, self.horizon(g), self.their_first())
            .iter()
            .filter_map(|&(d, _)| self.def(d))
            .find(|d| d.path_type >= 0)
            .map(|d| (d.path_type, footprint_half(d)));
        let Some((pt, half)) = raider else { return Vec::new() };
        self.raid_half.set(half);
        let mut c = self.raid_path_cache.borrow_mut();
        let key = (pt, self.enemy_home.x as i32, self.enemy_home.z as i32);
        if c.0 != key {
            let _t = TimeOnDrop::new(self, "raid_paths.reset");
            // their base moved: every path is from elsewhere. Another raider kind: its own set is kept, and what was
            // drawn from the last kind's paths goes
            if (c.0 .1, c.0 .2) != (key.1, key.2) {
                c.1.clear();
            }
            c.0 = key;
            self.behind_cache.borrow_mut().clear();
            self.raid_way_cache.borrow_mut().clear();
        }
        let mut out = Vec::new();
        for o in self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| !d.mobile && !d.is_armed()))
        {
            // a path not yet found is a walk the engine works out, charged as one (`WALK`): a raider kind seen for the
            // first time walked all 51 at once, 31 ms of one frame (rs275 replayed, 15:00, path type 30). Past the
            // frame's ceiling the pick goes on next frame (`miss_over`: the sites below are not weighed), the walks
            // found so far kept
            if !c.1.contains_key(&(pt, o.id)) {
                if !self.may_miss(super::WALK) {
                    continue;
                }
                let _t = TimeOnDrop::new(self, "raid_paths.miss");
                c.1.insert((pt, o.id), g.path_points(pt, self.enemy_home, o.pos, 0.0));
            }
            let p = c.1[&(pt, o.id)].clone();
            if !p.is_empty() {
                out.push((o.id, p));
            }
        }
        out
    }

    /// Whether `u` of def `ud` can hold a spot at `at` against `them`: a fighter is sent there and stays, but the commander
    /// works elsewhere and holds it only against raiders that cannot open its reach while it walks there (the rescue's
    /// `stays`, rs218): a faster one sees it coming, leaves and comes back once it has gone. Counted against every raid,
    /// the commander held and won back every far spot, `armck=14.9` over `armham=4.4` at 1:25 and three Construction
    /// Bots before a second fighter, while the rescue itself declined the Incisor at the middle (`armtide worth=0`) and
    /// it took the Tidal and our one extractor (rs263 f=2550, f=3795)
    fn holds_spot(&self, from: Vec3, ud: &Def, at: Vec3, them: &[(i32, f32)]) -> bool {
        if !ud.commander {
            return true;
        }
        let walk = (from.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON);
        them.iter()
            .filter_map(|&(id, _)| self.def(id))
            .filter(|rd| rd.mobile)
            .all(|rd| (rd.speed - ud.speed).max(0.0) * walk <= ud.range_ground)
    }

    /// Their `them` against our mix: the strength a spot's hold sets ours against, once a frame per raid (`en_cache`)
    fn raid_strength(&self, them: &[(i32, f32)]) -> f32 {
        let mix = self.our_mix();
        let bits = |v: &[(i32, f32)]| v.iter().map(|&(d, w)| (d, w.to_bits())).collect::<Vec<_>>();
        let key = (
            bits(them),
            bits(&mix),
            self.defs.e_inc.to_bits(),
            self.defs.e_sto_theirs.to_bits(),
            self.defs.spacing.to_bits(),
        );
        if let Some(&v) = self.en_cache.borrow().get(&key) {
            return v;
        }
        let v = self.force_of(them, &mix).strength();
        self.en_cache.borrow_mut().insert(key, v);
        v
    }

    /// Our ground fighters (the commander among them) that reach `at` within `t` seconds, as a force against `them`.
    pub fn fighters_in_time(&self, at: Vec3, t: f32, them: &[(i32, f32)]) -> Force {
        let mut have = Force::default();
        // each kind's force against them once, not once per unit
        let mut per_kind: crate::det::HashMap<i32, Force> = Default::default();
        let lists = self.own_lists();
        for &(pos, ud) in &lists.fighters {
            let Some(ud) = self.def(ud) else { continue };
            if (pos.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON) <= t
                && self.holds_spot(pos, ud, at, them)
            {
                let f = *per_kind
                    .entry(ud.id)
                    .or_insert_with(|| self.force_of(&[(ud.id, 1.0)], them));
                have = Force {
                    dps: have.dps + f.dps,
                    hp: have.hp + f.hp,
                };
            }
        }
        have
    }

    /// When a spot the raid has taken is ours again: the seconds until the last of our ground fighters (and the commander)
    /// is there, and the share the lot of them wins against the raid.
    fn retake(&self, at: Vec3, raid: &[(i32, f32)], whole: f32) -> (f32, f32) {
        // before any raider is known the spot is won back at the share the held part uses: what we have at home against
        // their force - not for certain (rs083: `won=1.00` with no fighter of ours, so every spot was kept in full and the
        // lab made Construction Bots, army 0 at 3:00 against BARb's 266; swing at 4:00)
        let _r1 = TimeOnDrop::new(self, "rt.hold");
        let mut t: f32 = 0.0;
        // the fighters that hold the spot, found once for both the time and the fight (each walk asked every unit again)
        let mut holding: Vec<&Def> = Vec::new();
        let lists = self.own_lists();
        for &(pos, ud) in &lists.fighters {
            let Some(ud) = self.def(ud) else { continue };
            if !self.holds_spot(pos, ud, at, raid) {
                continue;
            }
            holding.push(ud);
            t = t.max((pos.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON));
        }
        // what we meet there: the raid, and what of theirs holds the place by the time we arrive
        drop(_r1);
        let _r2 = TimeOnDrop::new(self, "rt.def");
        let mut them = raid.to_vec();
        them.extend(self.defenders(at, t));
        drop(_r2);
        if them.is_empty() {
            return (0.0, whole);
        }
        let _r3 = TimeOnDrop::new(self, "rt.force");
        let mut have = Force::default();
        // each kind's force against them once, not once per unit (rs266 31:00 replayed: `mex.held=9381/11981` ms)
        let mut per_kind: crate::det::HashMap<i32, Force> = Default::default();
        for ud in holding {
            let f = *per_kind
                .entry(ud.id)
                .or_insert_with(|| self.force_of(&[(ud.id, 1.0)], &them));
            have = Force {
                dps: have.dps + f.dps,
                hp: have.hp + f.hp,
            };
        }
        drop(_r3);
        let _r4 = TimeOnDrop::new(self, "rt.str");
        let en = self.raid_strength(&them);
        (t, super::army::share(have.strength(), en))
    }

    /// The share of a raid on an extractor at `at` that we win: what reaches it before the raid has killed it (our
    /// fighters in time, the towers whose reach covers it) against the raid. A spot by the army or a tower is held; one
    /// where nothing of ours can be in time is the raid's once it comes - the army's share against their whole army is
    /// no help to an extractor it can't reach (rs066: every spot got the army's share alike, 24 Construction Bots died
    /// and 50 extractors were lost to Grunts at spots far from the army, `mex:armmex@2616,4600 v=11789`). `whole` is the
    /// share used before any raider is known.
    #[allow(clippy::too_many_arguments)]
    fn spot_held(
        &self,
        at: Vec3,
        mex: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        frame: Option<(f32, f32)>,
        builder: Option<i32>,
        guard: Option<&Def>,
    ) -> f32 {
        let me = [(mex.id, 1.0)];
        // the raid and, wherever it stands, what of theirs is there already: an extractor under their tower or by their
        // commander dies to it however soon our fighters come
        let _h1 = TimeOnDrop::new(self, "held.def");
        let there = self.defenders(at, 0.0);
        drop(_h1);
        if (raid.is_empty() || raid_hp <= 0.0) && there.is_empty() {
            return whole;
        }
        let mut them = if raid_hp > 0.0 {
            raid.to_vec()
        } else {
            Vec::new()
        };
        them.extend(there);
        let dps = self.force_of(&them, &me).dps.max(f32::EPSILON);
        // a frame is not the building: its health rises with its build progress (engine rule), from what it has when the
        // raid comes, at `health / build time` a second while it is built; it dies once the raid's damage outruns that
        // (rs139 12:00: `lab:armlab ... won=0.92` read at the lab's full health with Gators 183 away; three Bot Lab frames at
        // (1696,1328) killed in 3 s, 11 of 12 lab frames and 12 of 14 Advanced Solars lost unfinished 10:00-16:00)
        let t_kill = match frame {
            Some((h0, grow)) if dps > grow => h0 / (dps - grow),
            _ => mex.health / dps,
        };
        let _h2 = TimeOnDrop::new(self, "held.fit");
        let mut have = self.fighters_in_time(at, t_kill, &them);
        drop(_h2);
        // the frame's own builder stands at it while it builds (an order to build walks it there), so an armed one is
        // there whatever its way now: counted from where it stood when weighing, the commander about to walk to the
        // pond read as 1043 away and every Tidal frame there `won=0.00` (rs258 f=1080 `energy:armtide@1576,1016
        // [frame_risk=227 won=0.00]`), while the Hooked winner on our start built two there with its commander at
        // 0:54 and 1:20 (1415ee.. TM_SlickLikeVik, d_unit armtide done_f)
        if let Some((_, ud)) = builder
            .and_then(|id| self.world.own.get(&id))
            .and_then(|u| self.def(u.def).map(|ud| (u, ud)))
            .filter(|(u, ud)| {
                ud.is_armed()
                    && !ud.flies
                    && (u.pos.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON)
                        > t_kill
            })
        {
            let f = self.force_of(&[(ud.id, 1.0)], &them);
            have = Force {
                dps: have.dps + f.dps,
                hp: have.hp + f.hp,
            };
        }
        // a tower we would put up beside it: it stands by the spot, so whatever reaches the spot is in its reach
        if let Some(t) = guard {
            have = Force {
                dps: have.dps + self.dps_vs(t, &them),
                hp: have.hp + t.health,
            };
        }
        let _h3 = TimeOnDrop::new(self, "held.towers");
        let stand = self.raider_stand(at, self.raid_reach(&them), None);
        for &(qpos, qd) in &self.own_lists().towers {
            let Some(qd) = self.def(qd) else { continue };
            // where the raider stands to fire on it, not the spot itself (raider_stand; rs237)
            if qpos.d2(&stand) <= qd.range_ground {
                have = Force {
                    dps: have.dps + self.dps_vs(qd, &them),
                    hp: have.hp + qd.health,
                };
            }
        }
        drop(_h3);
        let _h4 = TimeOnDrop::new(self, "held.en");
        let en = self.raid_strength(&them);
        drop(_h4);
        // the spot is kept at our share of the fight over it: what of ours gets there before the raid has killed it
        // against the raid. Their whole army coming is a threat to every building alike (a solar, a tower, the lab),
        // and it is the army's fight; capping the extractor alone by it made every spot, the ones at home too, worth
        // less than a solar while our army was behind (rs069: extractors stuck at 6 from 7:00, near spots at
        // v=-290, builders on solars and Dragon's Claws, metal stalled 3:00-12:00)
        super::army::share(have.strength(), en)
    }

    /// The share of a raid on a standing lab at `at` that we win: what of ours is there before the raid has killed it -
    /// our fighters from where they stand, the commander from home (where it works once the lab is up), our first
    /// fighter from the lab while we have none (first_guard), and the towers that cover it - against the raid
    /// (spot_held, with the commander where it will be)
    #[allow(clippy::too_many_arguments)]
    fn lab_held(
        &self,
        g: &Game,
        at: Vec3,
        lab: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        reach: f32,
    ) -> f32 {
        let there = self.defenders(at, 0.0);
        if (raid.is_empty() || raid_hp <= 0.0) && there.is_empty() {
            return whole;
        }
        let mut them = if raid_hp > 0.0 {
            raid.to_vec()
        } else {
            Vec::new()
        };
        them.extend(there);
        let t_kill = lab.health / self.force_of(&them, &[(lab.id, 1.0)]).dps.max(f32::EPSILON);
        let mut have = Force::default();
        let mut fighter = false;
        // each kind's force against them once, not once per unit
        let mut per_kind: crate::det::HashMap<i32, Force> = Default::default();
        for &(pos, ud) in &self.own_lists().fighters {
            let Some(ud) = self.def(ud) else { continue };
            let from = if ud.commander { self.home } else { pos };
            if (from.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON) <= t_kill {
                let f = *per_kind
                    .entry(ud.id)
                    .or_insert_with(|| self.force_of(&[(ud.id, 1.0)], &them));
                have = Force {
                    dps: have.dps + f.dps,
                    hp: have.hp + f.hp,
                };
                fighter |= !ud.commander;
            }
        }
        if !fighter {
            if let Some((gd, k)) = self.guards_by(g, at, reach + t_kill) {
                let f = self.force_of(&[(gd, k)], &them);
                have = Force {
                    dps: have.dps + f.dps,
                    hp: have.hp + f.hp,
                };
            }
        }
        let stand = self.raider_stand(at, self.raid_reach(&them), None);
        for &(qpos, qd) in &self.own_lists().towers {
            let Some(qd) = self.def(qd) else { continue };
            // where the raider stands to fire on it, not the spot itself (raider_stand; rs237)
            if qpos.d2(&stand) <= qd.range_ground {
                have = Force {
                    dps: have.dps + self.dps_vs(qd, &them),
                    hp: have.hp + qd.health,
                };
            }
        }
        let en = self.raid_strength(&them);
        super::army::share(have.strength(), en)
    }

    /// What losing this builder costs: its own value, and for the commander where its death ends the game (deathmode
    /// com, the default) everything we own and the income we would earn over the horizon (rs073: the commander went
    /// 1700 out for an extractor on `risk=0` priced at its 2500 metal, and its death lost the game at 17:21)
    /// A unit at the prices our jobs are valued at: what its metal and energy would turn into if spent now.
    // Counted at its bare metal cost instead, a Construction Bot's rest read 90 against a stake at the jobs' prices
    // (p_m=86.8) of 1406126, and the commander refused to finish it at our lab (rs247 f=4200 `rest=90 com_risk=997`)
    pub fn priced(&self, d: &Def, eco: &Eco) -> f32 {
        d.cost_m * eco.p_m + d.cost_e * eco.p_e
    }

    fn at_stake(&self, g: &Game, eco: &Eco, b: &Def) -> f32 {
        let v = self.priced(b, eco);
        if !b.commander
            || self
                .setup
                .modoption("deathmode")
                .is_some_and(|m| m != "com")
        {
            return v;
        }
        // the game: all we own and all we make over the horizon, at the prices the jobs it is set against are valued
        // at. Its energy left out, the stake read 7800 at 1:43 while the middle's Tidal read `v=32465` for its energy
        // over the same horizon, and the commander walked to it on `com_risk=2888 way=0.37` (rs244 f=3090, offline)
        let owned: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| self.priced(d, eco))
            .sum();
        v.max(owned + (eco.m_inc * eco.p_m + eco.e_inc * eco.p_e) * self.horizon(g))
    }

    /// The commander's cover holds at our share of the fight against what of theirs we can't rule out.
    // cover saves the commander only as far as it holds: home fully (its towers, the lab, the way out), the army at
    // its share of the fight against what of theirs we can't rule out (`bound_m`: the commander's loss is the game).
    // Taken as cover at any strength, the army beside a site in the middle made the
    // commander's walk there read safe (rs243 f=7065: `convert:armfmkr@1512,1000 v=3197 [com_risk=101 way=0.00]`
    // with our army at 216 against their 691, while a Converter at home read `com_risk=3067`); it died there at
    // 4:51 to six Grunts and two Thuds
    fn com_hold(&self) -> f32 {
        super::army::share(
            self.force_of(&self.home_mix(), &self.enemy_mix())
                .strength(),
            self.enemy_force_bound().strength(),
        )
    }

    /// What the commander's job at `pos`, `busy` seconds from `from`, risks of `stake`: caught at the site by a raid
    /// before it is back under cover, or on the way there alone. Returns (risk, the way's share, route points).
    #[allow(clippy::too_many_arguments)]
    fn com_risk(
        &self,
        g: &Game,
        b: &Def,
        def: i32,
        from: Vec3,
        pos: Vec3,
        busy: f32,
        stake: f32,
        hold: f32,
        (ready, raider): (f32, f32),
    ) -> (f32, f32, usize, f32, f32) {
        let cover: Vec<(Vec3, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.pos, hold))
            .chain(std::iter::once((self.home, 1.0)))
            // home is where what holds it stands, not the start point alone: our lab and our towers hold as it does.
            // Home read as one point, the commander 150 from it at our own lab read caught, and it refused to finish a
            // Construction Bot there at `com_risk=251327 way=0.00` and a Sentry at 303945 (rs247 f=4200)
            .chain(
                self.world
                    .own
                    .values()
                    .filter(|o| o.done)
                    .filter(|o| {
                        self.def(o.def)
                            .is_some_and(|d| d.factory || (!d.mobile && d.is_armed()))
                    })
                    .map(|o| (o.pos, 1.0)),
            )
            .collect();
        // the share of a raid that catches it at q, `r` seconds before a raider gets there: by the cover it reaches
        // first among those that hold
        let caught_at = |q: &Vec3, r: f32| {
            cover
                .iter()
                .map(|(c, hold)| {
                    let bk = c.d2(q) / b.speed.max(f32::EPSILON);
                    1.0 - (1.0 - (bk / r.max(bk).max(f32::EPSILON)).min(1.0)) * hold
                })
                .fold(1.0f32, f32::min)
        };
        let reach = (ready + pos.d2(&self.enemy_home) / raider.max(f32::EPSILON))
            .min(self.foe_reach(g, pos));
        let caught = caught_at(&pos, reach);
        // the way there too: the walk passes points nearer their side than the site, each reached `t` seconds in;
        // where a raider gets there first the commander is caught on the way. Priced at the site alone, the walk
        // to a Converter on the shelf beside our base read `com_risk=338` while the only path up ran by BARb's
        // base; the commander died there on its third trip, our army 2-4x theirs (rs204 f=30555
        // `convert:armmakr@2568,1080 t=169`, at (580,256) f=32475, dead to a Brute at (520,563) 18:57)
        let route = self.walk_route(g, b.path_type, from, pos, b.build_distance);
        let pts = route.len();
        // no path given (already there, or none found): the straight walk, as `route_fire` reads it
        let route = if pts >= 2 { route } else { vec![from, pos] };
        let mut walked = 0.0f32;
        let mut on_way = 0.0f32;
        for w in route.windows(2) {
            walked += w[0].d2(&w[1]);
            let t = walked / b.speed.max(f32::EPSILON);
            let r = (ready + w[1].d2(&self.enemy_home) / raider.max(f32::EPSILON))
                .min(self.foe_reach(g, w[1]));
            let x = exposure(r, t) * caught_at(&w[1], r);
            if x <= on_way {
                continue;
            }
            // - and on the way it fights alone: the army's share (`whole`, 0.96 with ours 2-4x theirs) is won where
            // the army stands, not on a path through their side (rs204: `com_risk=812` with way=1.00 at f=30555)
            let them = self.raid_by(g, w[1], t, self.their_first());
            let mine = [(def, 1.0)];
            let alone = super::army::share(
                self.force_of(&mine, &them).strength(),
                self.force_of(&them, &mine).strength(),
            );
            on_way = on_way.max(x * (1.0 - alone));
        }
        // - and at the site it stands with the army's share or its own against what can come there by the job's end,
        // the better of the two: any raid read as one it loses, one Rascal-class raider 1.4 s off kept it from a Sentry
        // at our base it would have won alone (`com_risk=303945 hold=0.73 reach=1.4 caught=1.00`, rs247 f=4200)
        let them = self.raid_by(
            g,
            pos,
            walked / b.speed.max(f32::EPSILON) + busy,
            self.their_first(),
        );
        let mine = [(def, 1.0)];
        let alone = super::army::share(
            self.force_of(&mine, &them).strength(),
            self.force_of(&them, &mine).strength(),
        );
        let risk = stake * ((1.0 - hold.max(alone)) * exposure(reach, busy) * caught).max(on_way);
        (risk, on_way, pts, reach, caught)
    }

    /// The economy's state, metal and energy: 0 ok, 1 wasting (the room left fills within one slow update at the
    /// income not used), 2 stalling (the store can't cover one slow update of the demand beyond income). Read by the
    /// per-minute check (`[ANV-CHECK]`) and by a builder's plan: a plan made in one state is weighed again in another,
    /// as the prices it was made at (pM, pE) moved past what its order rested on
    pub fn eco_class(&self, g: &Game, eco: &Eco) -> (u8, u8) {
        let dt = SLOW as f32 / FPS;
        let one = |sto: f32, cur: f32, inc: f32, used: f32, dem: f32| {
            if sto > 0.0 && sto - cur <= (inc - used).max(0.0) * dt {
                1
            } else if cur < (dem - inc) * dt {
                2
            } else {
                0
            }
        };
        (
            one(eco.m_sto, eco.m_cur, eco.m_inc, g.usage(g.res_m), eco.dem_m),
            one(eco.e_sto, eco.e_cur, eco.e_inc, g.usage(g.res_e), eco.dem_e),
        )
    }

    /// The builder's kept plan, followed when nothing it rests on changed: its next job is issued as a full pick would
    /// issue it, without weighing every job again. Returns false when there is no plan or it is stale (logged with the
    /// reason, `[ANV-PLAN] ... stale`), and the full pick runs
    fn follow_plan(&mut self, g: &mut Game, bid: i32) -> bool {
        let Some(next) = self.plans.get(&bid).and_then(|p| p.jobs.front()).map(|x| (x.0.def, x.0.pos)) else {
            if self.plans.contains_key(&bid) {
                self.drop_plan(g, bid, "done");
            }
            return false;
        };
        // a job other than an extractor goes up where the builder then stands when the ground takes it, as the search
        // placed it (`next`): the site it found from the job before is beside that job, and that job's building stands
        // there now (vfy280 replayed: 2 of 7 plans read "can't be built" at the next job)
        let stand = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|d| (o.pos, d.build_distance)));
        if let Some((at, r)) = stand.filter(|_| self.def(next.0).is_some_and(|d| !d.is_mex())) {
            // and a planned site taken since (a lab and a Solar, vfy280 replayed f=1471, f=2521) goes up there too
            let open = g.can_build_at(next.0, next.1, self.facing_for(next.0, next.1));
            if let Some(p) = self.site(g, next.0, at, r).filter(|p| !open || p.d2(&at) < next.1.d2(&at)) {
                if let Some(j) = self.plans.get_mut(&bid).and_then(|p| p.jobs.front_mut()) {
                    j.0.pos = p;
                }
            }
        }
        let Some(plan) = self.plans.get(&bid) else {
            return false;
        };
        let eco = self.eco(g);
        let class = self.eco_class(g, &eco);
        let why = if plan.gen != self.plan_gen {
            Some("a building or builder lost, or a lab done".to_string())
        } else if plan.eco != class {
            Some(format!("economy {:?} -> {:?}", plan.eco, class))
        } else if let Some((j, safe)) = plan.jobs.front() {
            let foot = self.def(j.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            let foe = self.foe_reach(g, j.pos);
            if self.refused.iter().any(|r| r.0 == bid && r.1 == j.def && r.2.d2(&j.pos) < f32::EPSILON) {
                Some("its next job refused".to_string())
            } else if self.claims.iter().any(|c| c.2 != bid && c.0 == j.def && c.1.d2(&j.pos) <= foot) {
                Some("its next site taken by another builder".to_string())
            } else if *safe && foe < j.busy {
                Some(format!(
                    "a fighter of theirs reaches the next site in {foe:.0} s, before the job is done in {:.0} s",
                    j.busy
                ))
            } else if !g.can_build_at(j.def, j.pos, self.facing_for(j.def, j.pos)) {
                Some(format!(
                    "its next site can't be built ({}:{} at {:.0},{:.0})",
                    j.what,
                    self.def(j.def).map_or("?", |d| d.name.as_str()),
                    j.pos.x,
                    j.pos.z
                ))
            } else {
                None
            }
        } else {
            Some("done".to_string())
        };
        if let Some(w) = why {
            self.drop_plan(g, bid, &w);
            return false;
        }
        // a wreck can have fallen since the wrecks were weighed: weighed again then, and one that pays more a second than
        // the next job sends the builder to the full pick, which reclaims it
        let Some((j, _)) = self.plans.get(&bid).and_then(|p| p.jobs.front().cloned()) else {
            return false;
        };
        let rate = j.value / j.busy.max(f32::EPSILON);
        let wg = self.wreck_gen;
        if self.plans.get(&bid).is_some_and(|p| p.wreck_gen != wg) {
            let r = self.reclaim_best(g, &eco, bid).map(|x| x.2 / x.3.max(f32::EPSILON));
            if let Some(p) = self.plans.get_mut(&bid) {
                p.wreck_gen = wg;
                p.wreck_rate = r;
            }
        }
        if self.plans.get(&bid).and_then(|p| p.wreck_rate).is_some_and(|r| r > rate) {
            self.drop_plan(g, bid, "a wreck pays more a second than the next job");
            return false;
        }
        let left = self.plans.get_mut(&bid).map_or(0, |p| {
            p.jobs.pop_front();
            p.jobs.len()
        });
        if left == 0 {
            self.plans.remove(&bid);
        }
        self.plan_next.remove(&bid);
        g.log(&format!(
            "[ANV-PLAN] f={} u={bid} next as planned: {}:{}@{:.0},{:.0} v={:.0} t={:.0}, {left} left",
            g.frame,
            j.what,
            self.def(j.def).map_or("?", |d| d.name.as_str()),
            j.pos.x,
            j.pos.z,
            j.value,
            j.busy
        ));
        self.issue_job(g, bid, j);
        true
    }

    /// A plan let go, and why (`[ANV-PLAN] ... stale`): the count of these against the jobs followed is the feedback on
    /// how long a plan holds
    fn drop_plan(&mut self, g: &Game, bid: i32, why: &str) {
        if let Some(p) = self.plans.remove(&bid) {
            if let Some((j, _)) = p.jobs.front() {
                let kind = why.split([',', '(']).next().unwrap_or(why).trim().to_string();
                self.plan_was.insert(bid, (kind, j.def, j.pos));
            }
            g.log(&format!(
                "[ANV-PLAN] f={} u={bid} stale: {why}, {} jobs left, made at f={}",
                g.frame,
                p.jobs.len(),
                p.frame
            ));
        }
    }

    /// Seconds before an enemy fighter we know of can have p in its reach: the nearest of those remembered, from where
    /// it was last seen less the ground it may have covered since (rs073: 5 Brutes and a Reaper 300 from the
    /// commander's extractor while the job's risk read only their base, `safe=2 risk=0`).
    fn foe_reach(&self, g: &Game, p: Vec3) -> f32 {
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        self.world
            .enemies
            .values()
            // only those in sight or on radar now: one remembered long ago may be anywhere in a disc that grows with
            // the time since, and soon covers the base itself (rs076: every commander job, a converter at home as a
            // radar 1700 out, read `com_risk=23379` from 10:55, and it built nothing of its own after); the unseen are
            // the raid from their base above
            .filter(|e| e.los || e.radar)
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.mobile && d.is_armed() && (!d.builder || d.commander))
                    .map(|d| (e, d))
            })
            .map(|(e, d)| {
                (e.pos.d2(&p) - d.range_ground - e.uncertainty(&self.defs, g.frame, fastest))
                    .max(0.0)
                    / d.speed.max(f32::EPSILON)
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// Seconds until a fighter of ours (mobile or a tower, by its reach) covers `p`.
    fn our_guard_reach(&self, p: Vec3) -> f32 {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| {
                self.def(o.def)
                    .filter(|d| d.is_armed() && (!d.builder || d.commander))
                    .map(|d| (o.pos, d))
            })
            .map(|(at, d)| {
                let gap = (at.d2(&p) - d.range_ground).max(0.0);
                if gap <= 0.0 {
                    0.0
                } else if d.mobile {
                    gap / d.speed.max(f32::EPSILON)
                } else {
                    f32::INFINITY
                }
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// Seconds until a builder of theirs (a constructor or the commander) can reclaim at `p`: from where it stands if in
    /// sight or on radar, else from their likeliest base (`their_starts`, best first) at their fastest builder's speed.
    fn their_builder_reach(&self, p: Vec3) -> f32 {
        // those in sight or on radar from where they stand; one seen long ago may be anywhere in a disc that soon covers
        // the map (rs208 replayed: `t_them=0` on every wreck), so the rest walk from their base, where builders return to
        let seen = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.mobile && d.builder)
                    .map(|d| (e.pos, d))
            });
        let fastest_b = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).filter(|d| d.mobile && d.builder))
            .map(|d| (d.speed, d.build_distance))
            .fold(None, |a: Option<(f32, f32)>, x| {
                Some(a.map_or(x, |a| if x.0 > a.0 { x } else { a }))
            });
        let from_base = self
            .their_starts
            .first()
            .and_then(|&(_, s)| {
                fastest_b.map(|(sp, bd)| (s.d2(&p) - bd).max(0.0) / sp.max(f32::EPSILON))
            })
            .unwrap_or(f32::INFINITY);
        seen.map(|(at, d)| (at.d2(&p) - d.build_distance).max(0.0) / d.speed.max(f32::EPSILON))
            .fold(from_base, f32::min)
    }

    /// Our first fighter, while we have none: the quickest ground fighter our lab makes, and the seconds until it can
    /// stand at `at` - the lab finished (a frame of it by the commander's build power, none by the commander building
    /// the quickest one now), the unit made, and its walk from the lab. The same clock that tells us when their first
    /// raider comes (spot_hold).
    fn first_guard(&self, g: &Game, at: Vec3) -> Option<(i32, f32, f32)> {
        self.first_from_lab(g, at, |u| self.is_fighter(u) && !u.flies)
    }

    /// The first unit of a kind (`want`) our lab can stand at `at`, as first_guard reads it: (its def, the seconds until it
    /// is there, the seconds each one takes).
    fn first_from_lab(
        &self,
        _g: &Game,
        at: Vec3,
        want: impl Fn(&Def) -> bool,
    ) -> Option<(i32, f32, f32)> {
        let com = self.def(self.our_com)?;
        let bp = com.build_speed.max(f32::EPSILON);
        let labs: Vec<(&Def, Vec3, f32)> = {
            let had: Vec<(&Def, Vec3, f32)> = self
                .world
                .own
                .values()
                .filter_map(|o| {
                    self.def(o.def).filter(|d| d.factory && !d.mobile).map(|d| {
                        (
                            d,
                            o.pos,
                            if o.done {
                                0.0
                            } else {
                                (1.0 - o.progress).max(0.0) * d.build_time / bp
                            },
                        )
                    })
                })
                .collect();
            if had.is_empty() {
                com.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory && l.build_speed > 0.0)
                    .map(|l| (l, self.home, l.build_time / bp))
                    .collect()
            } else {
                had
            }
        };
        labs.iter()
            .flat_map(|(l, p, t)| {
                l.options
                    .iter()
                    .filter_map(|&u| self.def(u))
                    .filter(|u| want(u) && u.speed > 0.0)
                    .map(move |u| {
                        let each = u.build_time / l.build_speed.max(f32::EPSILON);
                        (u.id, t + each + p.d2(&at) / u.speed, each)
                    })
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
    }

    /// How long our constructor takes to build `d`: the quickest builder of what our labs (or the commander's labs) make
    fn con_build_secs(&self, d: &Def) -> f32 {
        let com = self.def(self.our_com);
        let labs: Vec<&Def> = {
            let had: Vec<&Def> = self
                .world
                .own
                .values()
                .filter_map(|o| self.def(o.def))
                .filter(|l| l.factory && !l.mobile)
                .collect();
            if had.is_empty() {
                com.map_or(Vec::new(), |c| {
                    c.options
                        .iter()
                        .filter_map(|&l| self.def(l))
                        .filter(|l| l.factory)
                        .collect()
                })
            } else {
                had
            }
        };
        let bp = labs
            .iter()
            .flat_map(|l| l.options.iter().filter_map(|&u| self.def(u)))
            .filter(|u| {
                u.builder && u.mobile && !u.commander && !u.flies && u.options.contains(&d.id)
            })
            .map(|u| u.build_speed)
            .fold(0.0, f32::max);
        d.build_time / bp.max(f32::EPSILON)
    }

    /// When another of our builders can first be building at `at`: a constructor we have (its walk), or the first one our
    /// lab makes (first_from_lab). What the commander builds there is worth the income it brings forward of that.
    fn other_builder_at(&self, g: &Game, at: Vec3, me: i32) -> f32 {
        let have = self
            .world
            .own
            .values()
            .filter(|q| q.done && q.id != me)
            .filter_map(|q| {
                self.def(q.def)
                    .filter(|d| d.builder && d.mobile && !d.commander && d.speed > 0.0)
                    .map(|d| q.pos.d2(&at) / d.speed)
            })
            .fold(f32::INFINITY, f32::min);
        let made = self
            .first_from_lab(g, at, |u| u.builder && u.mobile && !u.commander && !u.flies)
            .map_or(f32::INFINITY, |x| x.1);
        have.min(made)
    }

    /// The guards our lab can have at `at` by `by` seconds from now, while we have no fighter: its first one, and one more
    /// for every unit it makes before then (a player counts the Pawns the lab will have made by the time the raid is
    /// there, not the first alone). Counting only the first, one Pawn met one Rover at even odds and a Sentry was worth
    /// more than the lab at 0:49 (rs170: `have=45 bare=54`, four Sentries before the lab at 4:05).
    fn guards_by(&self, g: &Game, at: Vec3, by: f32) -> Option<(i32, f32)> {
        // made within the planning horizon, as every job is counted: with no raid at the site `t_kill` is unbounded and
        // the count read 4e8 (rs169 decide, `guard=424673280`)
        let by = by.min(self.horizon(g));
        self.first_guard(g, at)
            .filter(|x| x.1 <= by)
            .map(|(d, t, each)| (d, 1.0 + ((by - t) / each.max(f32::EPSILON)).floor()))
    }

    /// How a spot's income is kept: our share of the fight over it (`held`), the enemy's fastest ground raider's speed,
    /// and the seconds before they can field one at all.
    /// Our army and the commander, as they stand at home to fight for what is near it.
    fn home_mix(&self) -> Vec<(i32, f32)> {
        let mut home: Vec<(i32, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.def, 1.0))
            .collect();
        if self
            .world
            .own
            .values()
            .any(|o| o.def == self.our_com && o.done)
        {
            home.push((self.our_com, 1.0));
        }
        home
    }

    pub fn spot_hold(&self, g: &Game) -> (f32, f32, f32) {
        // read once a frame, and a pick cut short keeps the one it began with (`pick_clock`): read anew at each attempt,
        // the enemies seen between moved the share, every spot's held memo missed again and the pick never ended
        // (rs275 replayed, 15:00: no pick in the minute, a builder's pick dropped after 686 attempts over 762 frames,
        // each re-missing 36-247 `memo.held`)
        // kept for this frame and for the frame the pick under way began on, no other (the army asks it between attempts)
        let at = self.pick_clock(g.frame);
        if let Some(&v) = self.hold_seen.borrow().get(&at) {
            return v;
        }
        let v = self.spot_hold_now(g);
        let begun = self.pick_cut.map(|_| self.pick_frame.get());
        let mut c = self.hold_seen.borrow_mut();
        c.retain(|&f, _| f == g.frame || Some(f) == begun);
        c.insert(at, v);
        v
    }

    fn spot_hold_now(&self, g: &Game) -> (f32, f32, f32) {
        // what the armies fight over is kept in our share once the enemy's raiders can be there: a spot is safe for as
        // long as their fastest ground fighter needs from their base, then holds our share of its income
        // (our commander stands at home and fights for it as a unit of the army does: a raid on the spots by the base meets
        // it too)
        let home = self.home_mix();
        let held = super::army::share(
            self.force_of(&home, &self.enemy_mix()).strength(),
            self.enemy_force().strength(),
        );
        let raider = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| self.is_fighter(d) && !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        // and they have no raider before their commander has put up a lab and the lab has made one (the clock tells a
        // player as much): the quickest lab a commander builds, plus their quickest ground fighter from it, from the
        // start - until an armed enemy is seen
        let armed_seen = self.world.enemies.values().any(|e| {
            self.def(e.def)
                .is_some_and(|d| d.is_armed() && !d.builder && d.mobile)
        });
        let ready = if armed_seen {
            0.0
        } else {
            // at the frame the pick began (`pick_clock`): a key of the raid memo, by the frame now it changed each frame
            // and a pick cut short found none of its raids again (rs273 replayed: no pick in the first 2 minutes,
            // `memo.raid_miss=38522` a minute)
            (self.their_first() - seconds(self.pick_clock(g.frame))).max(0.0)
        };
        (held, raider, ready)
    }

    /// Every job this builder could take, valued. The best positive one is its pick.
    fn job_time(&self, part: &'static str, t: &mut std::time::Instant) {
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(part).or_insert((0.0, 0));
        e.0 += t.elapsed().as_secs_f64() * 1000.0;
        e.1 += 1;
        *t = std::time::Instant::now();
    }

    pub fn jobs(&self, g: &Game, eco: &Eco, bid: i32) -> Vec<Pick> {
        let mut tj = std::time::Instant::now();
        self.site_miss.borrow_mut().clear();
        let Some(o) = self.world.own.get(&bid) else {
            return vec![];
        };
        let Some(b) = self.def(o.def) else {
            return vec![];
        };
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        let mut out = Vec::new();
        // extractor picks as (index in out, metal they keep over the horizon, the rest of their value): their metal is
        // priced once the labs below say what it turns into
        let mut mexes: Vec<(usize, f32, f32, f32, f32)> = Vec::new();
        let mut towers: Vec<usize> = Vec::new();
        // the draw of the best lab worth building: metal it will spend once it stands
        let mut planned: f32 = 0.0;
        // and the planned lab's energy draw with it (dm, de)
        let mut planned_e: (f32, f32) = (0.0, 0.0);
        // what a metal of flow turns into in the best lab that is held back by metal (a player's next use for it)
        let mut lab_rate: f32 = 1.0;
        let (held, raider, ready) = self.spot_hold(g);
        let whole = held;
        self.job_time("setup", &mut tj);
        for &opt in &b.options {
            // the pick is cut for this frame (`may_miss`): its finds are kept, the rest is looked at next frame
            if self.miss_over.get() {
                return vec![];
            }
            let Some(d) = self.def(opt) else { continue };
            // the part this option is timed under, from the time spent before the next one starts
            let part = if d.is_mex() {
                "mex"
            } else if d.factory {
                "lab"
            } else if d.builder {
                "nano"
            } else if d.is_armed() {
                "tower"
            } else if d.param("energyconv_capacity").is_some() {
                "convert"
            } else if d.radar > 0.0 {
                "radar"
            } else {
                "other"
            };
            let _t = TimeOnDrop::new(self, part);
            if d.mobile || (d.max_this > 0 && self.world.count(opt) as i32 >= d.max_this) {
                continue;
            }
            if d.is_mex() {
                let ext = self.extractors();
                let open: Vec<bool> = self
                    .spots
                    .iter()
                    .map(|s| self.spot_open_in(g, s, opt, &ext))
                    .collect();
                // the income of the spots still open: what a constructor's time goes to, one after another
                let open_m: f32 = self
                    .spots
                    .iter()
                    .zip(&open)
                    .filter(|(_, o)| **o)
                    .map(|(s, _)| s.metal * d.extracts)
                    .sum();
                for (si, (s, &is_open)) in self.spots.iter().zip(&open).enumerate() {
                    // an extractor of ours that makes less than this one is a spot too: built over, it makes the difference
                    // (a player's advanced constructors go to their extractors first; rs077: BARb's advanced lab at 13:39,
                    // Mohos from 17:00, 12 by 26:00 and income 162.6 against our 57.1 - we had no such job, so an advanced
                    // constructor, and the lab that makes it, were worth nothing: `lab:armalab@1672,2776 v=-618`)
                    let old = if is_open {
                        None
                    } else {
                        let r = (d.xsize.max(d.zsize) * 8) as f32;
                        let mine = ext.ours.iter().find(|q| {
                            q.2 && q.0.d2(&s.pos) < r.max(g.extractor_radius())
                                && self.def(q.1).is_some_and(|qd| qd.extracts < d.extracts)
                        });
                        match mine {
                            Some(q)
                                if !self
                                    .claims
                                    .iter()
                                    .any(|c| c.1.d2(&s.pos) < r.max(g.extractor_radius())) =>
                            {
                                self.def(q.1)
                            }
                            _ => continue,
                        }
                    };
                    let _m0 = TimeOnDrop::new(self, "mex.walk");
                    let tt = self.travel_secs(g, b, o.pos, s.pos);
                    drop(_m0);
                    if !tt.is_finite() {
                        continue;
                    }
                    let tb = self.build_secs(eco, b.build_speed, d);
                    // overflowing metal is answered by a spender (a lab, valued by what it makes), not by fewer
                    // extractors: the income counts in full, at what a metal is worth now
                    // (over our own extractor: what it adds to it, and the old one's yield is lost while the new goes up)
                    let (gm, ge) = match old {
                        Some(od) => (
                            s.metal * (d.extracts - od.extracts),
                            energy_rate(d, g) - energy_rate(od, g),
                        ),
                        None => (s.metal * d.extracts, energy_rate(d, g)),
                    };
                    let idle = old.map_or(0.0, |od| s.metal * od.extracts * eco.p_m * tb);
                    let gain = gm * eco.p_m;
                    let left = (h - tt - tb).max(0.0);
                    // a spot inside the reach of an enemy tower we have seen is theirs from the start: what goes up there,
                    // and the builder putting it up, is under fire at once (rs068: armamex@4312,1832 by a Twin Guard, the
                    // army sent to defend it lost 17 Pawns, 9 to the tower)
                    // the spot's facts for this builder's kind, worked out once an update (`mex_facts_at`)
                    let f = {
                        let key = (si, b.id, d.id);
                        let kept = {
                            let mut c = self.mex_facts.borrow_mut();
                            if c.0 != self.memo_period() {
                                *c = (self.memo_period(), Default::default());
                            }
                            c.1.get(&key).cloned()
                        };
                        match kept {
                            Some(f) => f,
                            None => {
                                let f = std::rc::Rc::new(self.mex_facts_at(g, s.pos, b, d, ready, raider, held));
                                if !self.miss_over.get() {
                                    self.mex_facts.borrow_mut().1.insert(key, f.clone());
                                }
                                f
                            }
                        }
                    };
                    let towered = f.towered;
                    let safe = if towered || f.guarded {
                        0.0
                    } else {
                        (ready + s.pos.d2(&self.enemy_home) / raider.max(f32::EPSILON) - tt - tb)
                            .clamp(0.0, left)
                    };
                    let (raid_s, arrive) = (&f.raid, f.arrive);
                    let held = f.held;
                    let (back, won) = if towered { (left, 0.0) } else { (f.back, f.won) };
                    let again = (left - safe - back - tb).max(0.0);
                    let (spot_kept, spot_met) = Self::spot_odds(f.life, tb, left);
                    let kept =
                        (safe + (left - safe) * held + (1.0 - held) * won * again).min(spot_kept);
                    // or with a tower of ours beside it (the pair: see `mex_facts_at`)
                    let mut pair: Option<(f32, f32, f32, f32, &Def, f32)> = None;
                    for &(tid, held_t) in &f.towers {
                        let Some(t) = self.def(tid) else { continue };
                        let tb_t = self.build_secs(eco, b.build_speed, t);
                        let first = (tb_t - safe).clamp(0.0, (left - safe).max(0.0));
                        let kept_t = (safe
                            + first * held
                            + (left - safe - first).max(0.0) * held_t
                            + (1.0 - held_t) * won * again)
                            .min(spot_kept);
                        let cost = t.value(ev) * (1.0 + (1.0 - held_t));
                        let extra = gain * (kept_t - kept) - cost;
                        if extra > 0.0 && pair.as_ref().is_none_or(|p| extra > p.0) {
                            pair = Some((extra, kept_t, cost, tb_t, t, held_t));
                        }
                    }
                    let (kept, guard_m, guard_s, guard_note) = match &pair {
                        Some((_, k, c, tb_t, t, ht)) => {
                            (*k, *c, *tb_t, format!(" pair={} held_t={ht:.2}", t.name))
                        }
                        None => (kept, 0.0, 0.0, String::new()),
                    };
                    // the share of the horizon this spot's income is kept, as chosen (with its tower when paired): what
                    // follows reads it, not the bare spot's `held` - the pair `armllt held_t=0.99` read `kept=3/1835` for the
                    // commander, its lead and the spots moved forward counted at the bare `held=0.00` (rs268 f=630, the near
                    // spot (1976,1272); the commander built no extractor all game)
                    let share = kept / left.max(f32::EPSILON);
                    // the commander's build power is the only build power until the lab's constructors come: a spot one of
                    // them can take is worth to the commander only the income it brings forward of that. Counted over the
                    // whole horizon, the corner extractor (5.2 metal/s) read 16067 against the lab's 3967 at 0:00, the
                    // commander walked 40 s to it and the lab went up in the corner, 1154 from home (rs171; the winner on
                    // this map, 1415ee6a 54.6 skill, took the middle extractor at 0:20 and the corner by constructor at 2:54)
                    // Its cost is paid whoever builds it, so against that it cancels (charged in full, the middle
                    // extractor 480 from home read below its cost and left the opening too, rs171 decide f=0).
                    let _m5 = TimeOnDrop::new(self, "mex.risk");
                    let other = if b.commander {
                        self.other_builder_at(g, s.pos, bid)
                    } else {
                        f32::INFINITY
                    };
                    // And the constructor that doesn't build it here takes the next open spot sooner by its own build of
                    // it: every spot after moves forward by that (the constructors take the open spots one after another;
                    // counted for this spot alone, the middle extractor read `kept=24/1580` and left the commander's
                    // jobs: one extractor by 3:00, rs172; the winner 1415ee6a's commander took it at 0:20)
                    let (kept, paid) = if other.is_finite() {
                        let lead = (other - tt - tb).clamp(0.0, left);
                        let saved = self.con_build_secs(d);
                        let rest = (open_m - gm).max(0.0) / gm.max(f32::EPSILON);
                        (
                            (kept * lead / left.max(f32::EPSILON) + saved * rest * share).min(kept),
                            0.0,
                        )
                    } else {
                        (kept, d.value(ev))
                    };
                    let rebuild = if again > 0.0 {
                        d.value(ev) * (1.0 - share).max(0.0) * won
                    } else {
                        0.0
                    };
                    // the builder is at risk too (when a raider can first be there, and its own hold: `mex_facts_at`)
                    let (reach, own) = (f.reach, f.own);
                    // and the commander is the one unit their whole army comes for: where its death ends the game, a raid
                    // the spot's guard beats is not the fight it meets - the share it is held at is the whole army's
                    // (rs075: armcom at (3636,2891), 2100 out, `held=1.00 ... risk=72` against the raid mix, killed by
                    // 4 Lashers (cormist) and a Brute while our army was 3078 against 5210)
                    let _r3 = TimeOnDrop::new(self, "mex.r.com");
                    let held_b = if b.commander {
                        let out = tt + tb + s.pos.d2(&self.home) / b.speed.max(f32::EPSILON);
                        let late = self.raid_by(g, s.pos, out, self.their_first());
                        let late_hp = late
                            .iter()
                            .filter_map(|&(i, k)| self.def(i).map(|d| k * d.health))
                            .sum();
                        // (it holds what the raid by its first arrival holds, and more of theirs only lowers it; with
                        // nothing of theirs able to come, nothing is at stake)
                        self.spot_held(s.pos, b, &late, late_hp, 1.0, None, None, None)
                    } else {
                        own
                    };
                    // the spot's own record (`met`: the share of builds there a raid met within a build's time) is what
                    // happened with whatever guard we had, so the modelled hold does not discount it again: multiplied by
                    // (1 - held) it vanished where held read 1 (rs182: `1096,632 held=0.99 met=0.15 risk=1`; the spot at
                    // (1984,640) was begun 7 times and lost 7)
                    drop(_r3);
                    let _r4 = TimeOnDrop::new(self, "mex.r.stake");
                    let risk = self.at_stake(g, eco, b)
                        * ((1.0 - held_b) * exposure(reach, tt + tb)).max(spot_met);
                    drop(_r4);
                    // its energy over the time it stands: an upkeep is met by building the energy for it, which a player
                    // does rather than skip the extractor - the shortage's price holds only until that producer stands
                    // (rs179 0:36: `pE=15.078`, the first extractor `v=-5622` for its upkeep at that price over 132 s, a
                    // Tidal built instead and the first extractor at 1:32; by 3:00 `v=-294653`, lost at 4:00)
                    let ge = self.energy_flow(b, g, eco, ge, kept);
                    drop(_m5);
                    let _m6 = TimeOnDrop::new(self, "mex.note");
                    let v = gain * kept + ge - paid - rebuild - risk - idle - guard_m;
                    // (its metal kept, its energy, and what it costs in metal: the extractor, its rebuild, the builder at risk and the
                    // yield stopped while it goes up - each priced below at the same price as its metal)
                    mexes.push((
                        out.len(),
                        gm * kept,
                        ge,
                        // (the builder's risk is its priced value, metal at pM and energy at pE, as `idle` is: back to
                        // metal before the price below, or it counts pM twice - rs269 f=6285 a Construction Bot's walk
                        // to (1976,632) read `risk=2058` against its 1352 metal kept, every free middle spot below
                        // zero at pM=13.77, and Energy Converters went up with metal stalled at 4.0 from 3:00 to 9:00)
                        paid + rebuild + (risk + idle) / eco.p_m.max(f32::EPSILON) + guard_m,
                        left,
                    ));
                    // (its face is in metal: the builder's risk and its idle time back to metal, as above)
                    let face = (gm + energy_rate(d, g) * eco.e_floor) * kept
                        - paid
                        - rebuild
                        - (risk + idle) / eco.p_m.max(f32::EPSILON)
                        - guard_m;
                    let note = format!("[up={} gm={gm:.1} kept={kept:.0}/{left:.0} safe={safe:.0} held={held:.2} back={back:.0} won={won:.2} met={spot_met:.2} tw={} risk={risk:.0} arr={arrive:.0} raid={:.1}{guard_note}]", old.is_some() as u8, towered as u8, raid_s.iter().map(|r| r.1).sum::<f32>());
                    out.push(Pick {
                        def: opt,
                        pos: s.pos,
                        value: v,
                        face,
                        busy: tt + tb + guard_s,
                        what: "mex",
                        note,
                        from: 0.0,
                    });
                }
                continue;
            }
            if d.is_armed() && !d.factory && d.range_ground > 0.0 {
                // a tower holds what stands in its reach: the buildings there and what our extractors there yield over
                // the time left. It holds the share of them that it and the towers already there win against the army
                // that can come for them - the whole enemy army, the unseen part with it (rs037: BARb put 4660 metal into
                // towers and held; we had none, and lost our extractors to every raid)
                // what comes for an extractor while our army is elsewhere is the raid, not their whole army: the armed
                // units of theirs seen on our side (remembered where last seen), or before any came, one of their fastest
                // ground fighters - their army in full is met by ours (rs060: valued against en=5435, the whole army, no
                // Sentry ever ranked and none was built; 16 extractors lost to single Grunts 8:05-10:15)
                // (each site's defenders are measured against the raid that comes there, below)
                // a pick cut short weighs at the frame and from the place it began (`pick_clock`, `pick_at`), so the sites
                // it walked are walked once: redone at every retry, the walk of 81 sites charged 33 ms alone and the pick
                // was cut at the same place each frame (rs266 replayed 17:00: `looks=[2, 0, 10, 81]` at every retry, no
                // pick in 8 minutes the live game picked in)
                let seen = self.tower_seen.borrow().get(&opt).cloned();
                let (best, frames) = match seen {
                    Some(x) => x,
                    None => {
                let them = self.enemy_mix();
                let mut best: Option<(f32, Vec3, String, f32, f32)> = None;
                // where it stands: at an extractor of ours, or on the ground their raiders cross to reach ours - a tower
                // in reach of that ground fights every raid on what lies behind it, as a player closes a gap with a line
                // of Sentries (owner, 2026-11-30: "an impenetrable line of combined llts and units ... catch the fish in
                // a net"; Hooked winners: 1415ee6a a Sentry at (1696,1104) at 0:31, between the middle extractor and the
                // pond, standing all game; f2b2c46a three at their base's mouth (2208-2272,1344-1488) by 3:11, a Guard and a
                // Twin Guard at the middle (1744-1760,1200-1344) by 3:02. rs135/rs136: Incisors and their commander walked
                // that ground into our base unopposed, 5 extractors and the lab lost)
                let _ts = TimeOnDrop::new(self, "tower.setup");
                let paths = {
                    let _t = TimeOnDrop::new(self, "raid_paths");
                    self.raid_paths(g)
                };
                // each building's raid path by its id: found by a scan of every path for every building at every site, the
                // tower job took 129 s of compute per game minute late in rs228 (`tower=128813/10692` at f=48600), the game
                // ran at a third of its speed
                let path_of: crate::det::HashMap<i32, &Vec<Vec3>> =
                    paths.iter().map(|(id, p)| (*id, p)).collect();
                // a frame of this tower we already started is a site too, and the job there is only what is left of it; it
                // stands for every other site in its reach, as the lab's frame does (rs087). Each new site priced a whole
                // tower afresh and the frames already up counted for nothing: a builder flipped between sites 50-200 apart
                // every 15 frames, and 20 of 21 Sentry frames were left to decay (rs140 17:31-17:48: 8 frames at
                // (2112-2432,1808-1936), each `have=0`, none finished)
                let frames: Vec<(Vec3, f32)> = self
                    .world
                    .own
                    .values()
                    .filter(|q| !q.done && q.def == opt)
                    .map(|q| (q.pos, q.progress.clamp(0.0, 1.0)))
                    .collect();
                let mut cands: Vec<Vec3> = frames.iter().map(|f| f.0).collect();
                // every building a raid walks to is a site, the same ones `raid_paths` leads to, spaced a tower's half-reach
                // apart: with the extractors alone, the base's Solars were never one (rs214 2:07-6:41: Incisors and a
                // Leveler killed 9 of them and then the commander, energy 0-2 stored; the only tower offered was at the
                // middle extractor (1984,1184), `tower:armllt` never at the Solar field (2536-2664,1368-1496))
                for a in self.world.own.values().filter(|a| {
                    a.done
                        && self
                            .def(a.def)
                            .is_some_and(|ad| !ad.mobile && !ad.is_armed())
                }) {
                    if cands.iter().all(|c| c.d2(&a.pos) >= d.range_ground / 2.0) {
                        cands.push(a.pos);
                    }
                }
                for (_, p) in &paths {
                    // the path's points on our side, a tower's half-reach from every site already in, as the buildings
                    // are (the site is then sought within that half-reach, `site` below). Spaced along each path alone,
                    // the paths to 150 buildings that share most of their ground gave 731 sites a job, of which 86 stood
                    // half a reach apart, each priced for every builder (rs265 decide 20:00: `tower=12926` ms a game
                    // minute, 585933 sites)
                    for q in p
                        .iter()
                        .filter(|q| q.d2(&self.home) < q.d2(&self.enemy_home))
                    {
                        if cands.iter().all(|c| c.d2(q) >= d.range_ground / 2.0) {
                            cands.push(*q);
                        }
                    }
                }
                // a fighter stands in one place: it holds the site it reaches first, and the raid takes the others (rs137:
                // the commander counted at every site, `have=1197` against `en=214` everywhere, no Sentry ranked above
                // -104; Incisors and a Rascal killed three Solars at the start 2:13-2:23 while it fought at (2133,1332))
                let fighters: Vec<(Vec3, &Def)> = self
                    .world
                    .own
                    .values()
                    .filter(|u| u.done)
                    .filter_map(|u| {
                        self.def(u.def)
                            .filter(|ud| (self.is_fighter(ud) || ud.commander) && !ud.flies)
                            .map(|ud| (u.pos, ud))
                    })
                    .collect();
                let reach = |(p, ud): &(Vec3, &Def), at: Vec3| {
                    (p.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON)
                };
                let holds: Vec<usize> = fighters
                    .iter()
                    .map(|f| {
                        (0..cands.len())
                            .min_by(|&i, &j| reach(f, cands[i]).total_cmp(&reach(f, cands[j])))
                            .unwrap_or(0)
                    })
                    .collect();
                // what the tower's metal makes instead: the fighters our lab turns it into (its best fighter by the share it
                // moves, as the extractor job prices metal), which hold the site too if they get there in time, and every
                // other site and the attack besides. A player puts a tower only where the army it would have been can't be
                // in time: valued against no alternative, every tower worth its metal went up while the lab stood short of
                // metal (rs185: 37 Light Laser Towers, 3145 metal against BARb's 935, our metal stalled from 3:00 to the end
                // and our army 204 against 573 at 4:00, 703 against 1665 at 10:00; the Hooked winners 1415ee6a and
                // f2b2c46a one to three Sentries by 4:00, armies 540-650 and 364 by 2:00-3:00, runs/replays.db stats)
                let alt_lab: Option<(Vec3, f32, &Def)> = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done)
                    .filter_map(|q| {
                        self.def(q.def)
                            .filter(|ld| ld.factory && !ld.flies)
                            .map(|ld| (q.pos, ld))
                    })
                    .filter_map(|(lp, ld)| {
                        ld.options
                            .iter()
                            .filter_map(|&x| self.def(x))
                            .filter(|fd| self.is_fighter(fd) && !fd.flies)
                            .map(|fd| (fd, fd.value(ev).max(f32::EPSILON)))
                            .max_by(|a, b| {
                                (self.fighter_value(a.0) / a.1)
                                    .total_cmp(&(self.fighter_value(b.0) / b.1))
                            })
                            .map(|(fd, _)| (lp, ld.build_speed, fd))
                    })
                    .next();
                // only metal the store can't pay comes out of the lab's fighters: stored metal waits for a spender
                let displaced =
                    ((d.cost_m - eco.m_cur) / d.cost_m.max(f32::EPSILON)).clamp(0.0, 1.0);
                // a tower of another kind going up in reach guards here as well, framed or ordered by another builder:
                // counted by its own kind's frames only, a Dragon's Claw read `have=0` beside the Light Laser Tower
                // just ordered at the same extractor (rs156 0:50: `armdl@2976,112 have=0` 16 px from `armllt@2976,128`;
                // three towers before the lab, which stood at 3:53). The same at every site: taken once, not walked over
                // every unit of ours at each site
                let armed_up: Vec<(&Def, Vec3)> = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done && q.id != o.id)
                    .filter_map(|q| match q.job {
                        crate::world::Job::Build { def, pos } => Some((def, pos)),
                        _ => None,
                    })
                    .chain(
                        self.world
                            .own
                            .values()
                            .filter(|q| !q.done && q.def != opt)
                            .map(|q| (q.def, q.pos)),
                    )
                    .filter_map(|(k, p)| {
                        self.def(k)
                            .filter(|kd| !kd.mobile && kd.is_armed())
                            .map(|kd| (kd, p))
                    })
                    .collect();
                drop(_ts);
                let _tl = TimeOnDrop::new(self, "tower.loop");
                // the sites are counted against the frame's ceiling (`may_take`): 8 builders' sites took 22 ms of one
                // frame (rs266 replayed, 30:00: `tower.loop=22/8`, `tower.raid=14/211`); past it the pick goes on next frame
                let n_sites = if self.may_take(SITE, cands.len() as i64) { cands.len() } else { 0 };
                for (ci, &at) in cands.iter().enumerate().take(n_sites) {
                    let tb = self.build_secs(eco, b.build_speed, d);
                    let tt = at.d2(&o.pos) / b.speed.max(f32::EPSILON);
                    // the raid it fights: the first to stand at its site, or the one standing there once it is up, if
                    // that is later (raid_first, the extractors' raid; it was the units seen on our side, the same at
                    // every site and none from the unseen)
                    let raid = {
                        let _t = TimeOnDrop::new(self, "tower.raid");
                        let (raid, _, first_at) = self.raid_first_memo(g, at, ready, raider);
                        if tt + tb > first_at {
                            self.raid_then(g, at, tt + tb).0
                        } else {
                            raid
                        }
                    };
                    // one entry per kind: force_of weighs each pair of kinds, so a raid of 40 Grunts listed one by one
                    // against 100 buildings one by one was 4000 pairs for what 2 kinds against 10 tell (rs228 f=48600)
                    let raid = merge_kinds(&raid);
                    let en = self.force_of(&raid, &[(opt, 1.0)]).strength();
                    // who holds it (the towers, the fighters, the guard) is measured against the raid it meets, as the raid is measured against them (`bare`):
                    // measured against every unit their faction has (`enemy_mix` before any is seen), the lab's first Pawn
                    // read `have=16` against one Rover's `bare=54`, and a Sentry went up at 0:59, three more before the lab
                    // at 4:05 (rs170: `tower:armllt@3008,256 v=6401 ... en=0 bare=54 guard=31` over `lab v=3171`)
                    let vs_raid = if raid.is_empty() {
                        them.clone()
                    } else {
                        raid.clone()
                    };
                    // each kind's dps against the raid once a site, for the towers and the fighters alike: it was worked out
                    // for every building and fighter of ours, kind by kind again (rs266 31:00 replayed: `tower=4455/1886` ms)
                    let kind_dps: std::cell::RefCell<crate::det::HashMap<i32, f32>> =
                        Default::default();
                    let tower = |t: &Def| Force {
                        dps: *kind_dps
                            .borrow_mut()
                            .entry(t.id)
                            .or_insert_with(|| self.dps_vs(t, &vs_raid)),
                        hp: t.health,
                    };
                    let left = (h - tt - tb).max(0.0);
                    let (mut worth, mut have, mut hp) = (0.0, Force::default(), 0.0f32);
                    // behind it: what their raid can reach only through its reach - the ground it walks up to where it stands
                    // to fire (raider_stand). A building merely in reach is not guarded when the raider fires on it from
                    // outside (rs237: middle extractor 321 from our Sentry, killed 6 times by Gators firing from the west)
                    let r_raid = self.raid_reach(&raid);
                    let mut covered = 0;
                    let mut stands: Vec<(i32, f32)> = Vec::new();
                    let _tb = TimeOnDrop::new(self, "tower.behind");
                    let key = (
                        at.x.to_bits(),
                        at.z.to_bits(),
                        d.range_ground.to_bits(),
                        r_raid.to_bits(),
                    );
                    let cached = self.behind_cache.borrow().get(&key).cloned();
                    // with each one the metal of the spot it stands on (an extractor's; none for the rest): the same spot
                    // every time, found once instead of at every site for every builder
                    let ids = cached.unwrap_or_else(|| {
                        let _tm = TimeOnDrop::new(self, "tower.behind_miss");
                        let ways = self.raid_ways(r_raid, &path_of);
                        let ids: std::rc::Rc<Vec<(i32, f32)>> = std::rc::Rc::new(
                            ways.iter()
                                .filter(|w| w.behind(at, d.range_ground))
                                .map(|w| (w.id, w.spot))
                                .collect(),
                        );
                        self.behind_cache.borrow_mut().insert(key, ids.clone());
                        ids
                    });
                    for (q, spot) in ids
                        .iter()
                        .filter_map(|(i, m)| self.world.own.get(i).map(|q| (q, *m)))
                        .filter(|(q, _)| q.done)
                    {
                        let Some(qd) = self.def(q.def).filter(|qd| !qd.mobile) else {
                            continue;
                        };
                        if qd.is_armed() {
                            if q.pos.d2(&at) <= d.range_ground {
                                let f = tower(qd);
                                have = Force {
                                    dps: have.dps + f.dps,
                                    hp: have.hp + f.hp,
                                };
                            }
                        } else {
                            covered += 1;
                            stands.push((q.def, 1.0));
                            let metal = if qd.is_mex() { spot * qd.extracts } else { 0.0 };
                            // and an energy building what it makes over the time left, at the converter's rate as its cost
                            // is: priced at its build cost alone, the base's 8 Solars read `worth=671` against an Incisor
                            // raid, the tower lost to it (v=-6081), and the energy it cost left the commander without its
                            // D-gun (rs214 3:01 decide `tower:armllt@2536,1496 worth=671 have=1207 en=1642`; dead at 8:38)
                            let energy = energy_rate(qd, g).max(0.0) / ev.max(f32::EPSILON);
                            worth += qd.value(ev) + (metal + energy) * left;
                            hp += if q.hp > 0.0 { q.hp } else { qd.health };
                        }
                    }
                    // our fighters that reach it before the raid has killed what stands there hold it as a tower does:
                    // a tower pays where the army can't be in time (rs062: both Dragon's Claws at the start, 250 out,
                    // where the army stood; all 21 extractors lost stood 400-1700 from them)
                    drop(_tb);
                    let raid_dps = self.force_of(&raid, &[(d.id, 1.0)]).dps;
                    // within the horizon every job is valued over: a raid that can't hurt what stands there (no dps) read
                    // `t_kill` ~3e10 and every fighter "in time" (rs186: `by=32212254720` in the tower notes)
                    let t_kill = (hp / raid_dps.max(f32::EPSILON)).min(h);
                    for (_, fd) in fighters
                        .iter()
                        .enumerate()
                        .filter(|(k, fd)| holds[*k] == ci && reach(fd, at) <= t_kill)
                    {
                        let f = tower(fd.1);
                        have = Force {
                            dps: have.dps + f.dps,
                            hp: have.hp + f.hp,
                        };
                    }
                    // before we have a fighter, the lab's first one holds the site if it stands there before their first
                    // raider can (one clock for both: their lab and raider from the start, ours from now). A player puts the
                    // lab up first because its units get to every extractor before the raid does, and a tower guards only
                    // where they can't (rs158 0:59-2:34: four Light Laser Towers before the lab, each `have=0 en=0`, the lab
                    // done at 4:27 and outplayed at 6:00; the Hooked winner 1415ee6a one Sentry, lab at 0:54). In time is
                    // before the raid has killed what stands there, as for the fighters above: a weak early raider still
                    // needs `t_kill` (rs161 0:49: `from=22 en=0 guard=-1`, a Light Laser Tower at v=7000 over the lab's 3171,
                    // four towers before the lab, the lab done at 3:06)
                    let raid_at = (ready + at.d2(&self.enemy_home) / raider.max(f32::EPSILON))
                        .min(self.foe_reach(g, at));
                    let guard = if fighters.iter().any(|f| !f.1.commander) {
                        None
                    } else {
                        self.guards_by(g, at, raid_at + t_kill)
                    };
                    if let Some((gd, k)) = guard {
                        let f = self.force_of(&[(gd, k)], &vs_raid);
                        have = Force {
                            dps: have.dps + f.dps,
                            hp: have.hp + f.hp,
                        };
                    }
                    let f = tower(d);
                    // the frames in its reach go up as the job at their own site; here they stand as towers
                    let own_frame = frames.get(ci).map(|fr| fr.1);
                    for _ in frames.iter().enumerate().filter(|(k, fr)| {
                        Some(*k) != (ci < frames.len()).then_some(ci)
                            && fr.0.d2(&at) <= d.range_ground
                    }) {
                        have = Force {
                            dps: have.dps + f.dps,
                            hp: have.hp + f.hp,
                        };
                    }
                    for &(qd, qp) in &armed_up {
                        if qp.d2(&at) <= d.range_ground {
                            let t = tower(qd);
                            have = Force {
                                dps: have.dps + t.dps,
                                hp: have.hp + t.hp,
                            };
                        }
                    }
                    let with = Force {
                        dps: have.dps + f.dps,
                        hp: have.hp + f.hp,
                    };
                    // without the tower the raid fights what stands there - our fighters in time and the buildings, which
                    // don't shoot back - not a tower (rs138: Grunts read `en=0` against a Sentry that outranges them, and
                    // with nothing of ours there `share(0, 0)` held half; the Grunts killed 4 extractors and the lab 2:28-5:03)
                    let mut vs = stands.clone();
                    vs.extend(
                        fighters
                            .iter()
                            .enumerate()
                            .filter(|(k, fd)| holds[*k] == ci && reach(fd, at) <= t_kill)
                            .map(|(_, fd)| (fd.1.id, 1.0)),
                    );
                    vs.extend(guard);
                    let vs = merge_kinds(&vs);
                    let en_bare = if vs.is_empty() {
                        en
                    } else {
                        self.force_of(&raid, &vs).strength()
                    };
                    let held = super::army::share(have.strength(), en_bare);
                    // with the tower the raid fights the tower and all that stood there before, as `held` reads it without:
                    // measured against the tower alone, the gain was mostly the change of yardstick (rs185 decide:
                    // `have=2683 with=3033` - the tower's +13% - against `bare=4210 en=2588`, v=10986, and 37 Light Laser
                    // Towers went up)
                    let mut vs_with = vs.clone();
                    vs_with.push((opt, 1.0));
                    let en_with = self.force_of(&raid, &vs_with).strength();
                    let gain = (super::army::share(with.strength(), en_with) - held).max(0.0);
                    let cost = d.value(ev) * (1.0 - own_frame.unwrap_or(0.0));
                    // the same metal as the lab's fighters: out after their build at the lab's power, then the walk; they
                    // hold the site when there before the raid has killed what stands there (as the fighters above). Their
                    // net worth here (worth they hold less their metal, never below none) is what the tower must beat
                    let mut alt_in = (0.0f32, -1.0f32);
                    let alt = alt_lab.map_or(0.0, |(lp, lbp, fd)| {
                        let n = cost * displaced / fd.value(ev).max(f32::EPSILON);
                        let out = n * fd.build_time / lbp.max(f32::EPSILON) + reach(&(lp, fd), at);
                        alt_in = (n, out);
                        // on the tower's clock: it holds nothing before it stands either (rs185 decide: `out20/by18`
                        // against a tower up in 70-125 s, every fighter alternative read too late)
                        if n <= 0.0 || out > (raid_at + t_kill).max(tt + tb) {
                            return 0.0;
                        }
                        let f = self.force_of(&[(fd.id, n)], &vs_raid);
                        let mut vs_alt = vs.clone();
                        vs_alt.push((fd.id, n));
                        let s_alt = super::army::share(
                            Force {
                                dps: have.dps + f.dps,
                                hp: have.hp + f.hp,
                            }
                            .strength(),
                            self.force_of(&raid, &vs_alt).strength(),
                        );
                        (worth * (s_alt - held).max(0.0) - cost * displaced).max(0.0)
                    });
                    let v = worth * gain - cost - alt;
                    if best.as_ref().is_none_or(|x| v > x.0) {
                        best = Some((v, at, format!("[worth={worth:.0} have={:.0} with={:.0} en={en:.0} bare={en_bare:.0} guard={:.0} covers={covered} frame={:.2} enw={en_with:.0} alt={alt:.0}/n{:.2}/out{:.0}/by{:.0} at={:.0},{:.0}", have.strength(), with.strength(), guard.map_or(-1.0, |x| x.1), own_frame.unwrap_or(-1.0), alt_in.0, alt_in.1, (raid_at + t_kill).max(tt + tb), at.x, at.z), worth * gain, held));
                    }
                }
                drop(_tl);
                if !self.miss_over.get() {
                    self.tower_seen.borrow_mut().insert(opt, (best.clone(), frames.clone()));
                }
                (best, frames)
                    }
                };
                let _tsite = TimeOnDrop::new(self, "tower.site");
                let Some((v, at, note, guards, held)) = best else {
                    continue;
                };
                // on a frame, the order builds the frame on
                let Some(pos) = (if frames.iter().any(|f| f.0.d2(&at) < f32::EPSILON) {
                    Some(at)
                } else {
                    self.site(g, opt, at, d.range_ground / 2.0)
                }) else {
                    continue;
                };
                let tt = self.travel_secs(g, b, o.pos, pos);
                let tb = self.build_secs(eco, b.build_speed, d);
                // a tower guards from when it stands: for the part of its build a raider can already be there it guards
                // nothing, and the frame is lost at the share the guard already there loses (rs092: a Dragon's Claw,
                // `t=130`, chosen by three constructors at 3:14 against an Incisor in our base, stood at 6:33 - the
                // commander had killed the Incisor at 3:50 - while no extractor went up 2:53-4:35. The 1v1 Armada players
                // build Sentries, up in seconds, in 70 of 86 games before 6:00 and no Dragon's Claw: runs/replays.db built)
                let exp = exposure(self.foe_reach(g, pos), tt + tb);
                let lost = d.value(ev) * (1.0 - held) * exp;
                let v = v - guards * exp - lost;
                // and it guards from when a raid can first stand there: before, what it covers is not under threat, and
                // a tower standing then holds no more than one put up just in time (rs151/rs153 0:49: a Light Laser Tower
                // at the corner extractor (2976,128), 2900 from their base, `v=7000 ... en=0` against the lab's 3171, no
                // enemy unit out; three went up before the lab and none was ever shot at. The Hooked winner 1415ee6a put
                // its first Sentry at the middle, on the raid's way, and its lab at 0:54)
                let from = (ready + pos.d2(&self.enemy_home) / raider.max(f32::EPSILON))
                    .min(self.foe_reach(g, pos));
                let note = format!("{note} exp={exp:.2} lost={lost:.0} from={from:.0}]");
                towers.push(out.len());
                out.push(Pick {
                    def: opt,
                    pos,
                    value: v,
                    face: v,
                    busy: tt + tb,
                    what: "tower",
                    note,
                    from,
                });
                continue;
            }
            if d.radar > 0.0
                && d.weapons.is_empty()
                && !d.factory
                && !d.builder
                && !d.is_mex()
                && energy_rate(d, g) <= 0.0
            {
                // a radar shows what hits us unseen: where shooters we could neither see nor had on radar cost us metal
                // (measured this game, the rate so far), seen they are answered - the army takes its square-law share
                // of that loss back. Hits already in a radar's reach are not counted again (rs055/rs056: no radar all
                // game; Wolverines and Levelers never seen killed 95 Pawns in 13:xx and the commander)
                let secs = (g.frame as f32 / FPS).max(1.0 / FPS);
                // the radars we have: standing, still a frame, or another builder's job. Counted only once standing, a
                // second builder saw the way uncovered while the first one's radar went up and put another beside it
                // (owner's game, Comet Catcher Remake, 2026-12-02: "you also built 2 radars next to one another")
                let radars: Vec<(Vec3, f32)> =
                    self.world
                        .own
                        .values()
                        .filter_map(|r| {
                            self.def(r.def)
                                .filter(|rd| !rd.mobile && rd.radar > 0.0)
                                .map(|rd| (r.pos, rd.radar))
                        })
                        .chain(
                            self.world.own.values().filter(|w| w.id != o.id).filter_map(
                                |w| match w.job {
                                    Job::Build { def, pos } => self
                                        .def(def)
                                        .filter(|rd| !rd.mobile && rd.radar > 0.0)
                                        .map(|rd| (pos, rd.radar)),
                                    _ => None,
                                },
                            ),
                        )
                        .collect();
                let hits: Vec<(Vec3, f32)> = self
                    .world
                    .unseen_hits
                    .iter()
                    .filter(|h| !radars.iter().any(|r| h.0.d2(&r.0) <= r.1))
                    .map(|h| (h.0, h.2))
                    .collect();
                let answered =
                    super::army::share(self.our_force().strength(), self.enemy_force().strength());
                let best = self
                    .world
                    .own
                    .values()
                    .filter(|a| a.done && self.def(a.def).is_some_and(|ad| !ad.mobile))
                    .map(|a| {
                        (
                            hits.iter()
                                .filter(|h| h.0.d2(&a.pos) <= d.radar)
                                .map(|h| h.1)
                                .sum::<f32>(),
                            a.pos,
                        )
                    })
                    .max_by(|x, y| x.0.total_cmp(&y.0));
                // and what it tells: their army comes to ours along the way between the bases, and a radar on our front
                // edge of that way sees it pass - the metal of their army we only estimate is then counted, not assumed,
                // for the share of that way its reach covers. A player puts one up by 3:20 (99 of 107 1v1 winners,
                // runs/replays.db `built`, quartiles 2.6-3.8 min, 4 by 10:00) and needs no unseen hit to do it (rs100: no
                // radar all game, `radar ... v=-71 [lost=33]`, while the army stood on defend against `budget=7115`, BARb's
                // real army 2890; #133)
                // - the army whose place we don't know now: their army (the estimate, or the fighters seen if more) less
                // what is in our sight or on our radar this moment. A unit seen once and gone is not known: where it
                // stood is stale (rs114 3:00-6:00: `unseen=0` with BARb's army last seen, the radar valued at its cost
                // and never built - owner, 2026-11-30: "WHY NO RADAR")
                let unseen_m = self.enemy_ctx().unknown_m;
                let way = self.home.d2(&self.enemy_home).max(f32::EPSILON);
                let front = self
                    .world
                    .own
                    .values()
                    .filter(|a| a.done && self.def(a.def).is_some_and(|ad| !ad.mobile))
                    .map(|a| a.pos)
                    .min_by(|x, y| x.d2(&self.enemy_home).total_cmp(&y.d2(&self.enemy_home)));
                // the share of the way between the bases a radar reaches, less what our standing radars reach of it
                // already: one that died leaves its part uncovered again
                let spans: Vec<(f32, f32)> = radars
                    .iter()
                    .filter_map(|r| chord_span(self.home, self.enemy_home, r.0, r.1))
                    .collect();
                let covered = span_union(spans.clone());
                let (_, at) = match best.filter(|b| b.0 > 0.0) {
                    Some(b) => b,
                    None => match front {
                        Some(f) => (0.0, f),
                        None => continue,
                    },
                };
                let Some(pos) = self.site(g, opt, at, d.radar / 2.0) else {
                    continue;
                };
                // the unseen hits it shows are those in its reach from where it will stand, not from the building it was
                // looked for by: counted from that building, a radar 129 out from a standing one was paid for hits only
                // the standing one reached (rs259 f=15450: `radar:armrad@2800,1344 v=4 [lost=52 ... cover=0.11]`, the
                // first at 2784,1472 up since f=13367)
                let lost: f32 = hits
                    .iter()
                    .filter(|h| h.0.d2(&pos) <= d.radar)
                    .map(|h| h.1)
                    .sum::<f32>();
                // what this one adds: the stretch of the way it reaches that no other radar reaches. Taken as its chord
                // less the total covered, one beside a standing radar still added its whole chord
                let cover =
                    chord_span(self.home, self.enemy_home, pos, d.radar).map_or(0.0, |sp| {
                        let mut with = spans.clone();
                        with.push(sp);
                        ((span_union(with) - covered).max(0.0) / way).min(1.0)
                    });
                let tt = self.travel_secs(g, b, o.pos, pos);
                let tb = self.build_secs(eco, b.build_speed, d);
                let left = (h - tt - tb).max(0.0);
                let info = unseen_m * cover * left / h.max(f32::EPSILON);
                let v = lost / secs * left * answered + info - d.value(ev);
                out.push(Pick { def: opt, pos, value: v, face: v, busy: tt + tb, what: "radar", note: format!("[lost={lost:.0} secs={secs:.0} answered={answered:.2} unknown_m={unseen_m:.0} covered={covered:.0}/{way:.0} cover={cover:.2} info={info:.0}]"), from: 0.0 });
                continue;
            }
            // a converter turns energy nothing spends into metal: the energy income beyond what our spending and
            // upkeep draw, the converters we have already take, and the store can still hold over the time left - at
            // its own rate (capacity energy/s buys capacity x efficiency metal/s), the metal worth what we spend it on
            // (rs069: energy WASTE 38-62/s at 6, 9-12 min while metal stalled 3:00-12:00; no converter was a job)
            if let (Some(cap), Some(eff)) = (
                d.param("energyconv_capacity")
                    .and_then(|s| s.parse::<f32>().ok()),
                d.param("energyconv_efficiency")
                    .and_then(|s| s.parse::<f32>().ok()),
            ) {
                // searched as far as the builder can walk and still finish it within the horizon: the value prices the
                // walk, so a far site is weighed, not hidden (rs116: from 7:46 `nosite=armfmkr,armmakr,armsolar,armtide,
                // armwin` with room=1470 energy and pM=7.15 - the old reach, the walk a build takes, held no free spot)
                let Some(pos) = self.site(
                    g,
                    opt,
                    self.home,
                    b.build_distance
                        .max(b.speed * (h - self.build_secs(eco, b.build_speed, d)).max(0.0)),
                ) else {
                    continue;
                };
                let tt = self.travel_secs(g, b, o.pos, pos);
                let tb = self.build_secs(eco, b.build_speed, d);
                let left = (h - tt - tb).max(0.0);
                let have: f32 = self
                    .world
                    .own
                    .values()
                    .filter_map(|q| self.def(q.def))
                    .filter_map(|qd| {
                        qd.param("energyconv_capacity")
                            .and_then(|s| s.parse::<f32>().ok())
                    })
                    .sum();
                let room = (eco.e_sto - eco.e_cur).max(0.0) / left.max(f32::EPSILON);
                // what is drawn is what the engine spends now, the converters we have among it: the jobs' full demand
                // runs only as far as metal lets it (rs070: over=0.0 against dem_e while energy WASTE 109-119/s with
                // metal stalled 11-13 min)
                // and what the jobs ask for counts even where the engine could not give it: short of energy, what is drawn
                // falls below the income's worth of asks (rs071: over=87.9 at f=18780 with energy STALL at 10 min; 3 of 4
                // converters built in stall minutes)
                // and what the jobs will draw as far as metal lets them, the metal stock spread over the time left among
                // it: what is drawn this moment misses a builder between orders (rs079: over=6.9 at 52 s with the
                // commander between jobs, dem_e=84.8 against 1000 metal in store; energy stalled at 1:00)
                let m_run = if eco.dem_m > 0.0 {
                    ((eco.m_inc + eco.m_cur / left.max(f32::EPSILON)) / eco.dem_m).min(1.0)
                } else {
                    1.0
                };
                let asked = (eco.dem_e - eco.e_upkeep) * m_run + eco.e_upkeep;
                // and what the engine pulls is drawn only as far as metal lets the jobs run: in a metal stall each job
                // takes the measured share of its asks the metal covers (metal use over pull), and the energy with it
                // (rs193 f=4050: income 164, use 41.8, pull 192 with metal use 4.0 of pull 17.8 - `over=0.0` while the
                // store sat full 1350/1350 from 2:15 and the lab waited on metal to 3:02; the converter read v=-97)
                let m_share = if g.pull(g.res_m) > 0.0 {
                    (g.usage(g.res_m) / g.pull(g.res_m)).min(1.0)
                } else {
                    1.0
                };
                let pulled = eco.e_upkeep + (g.pull(g.res_e) - eco.e_upkeep).max(0.0) * m_share;
                let over = (eco.e_inc - g.usage(g.res_e).max(pulled).max(asked) - room).max(0.0);
                let m = over.min(cap) * eff;
                let v = m * eco.p_m * left - d.value(ev);
                let face = m * left - d.value(ev);
                out.push(Pick { def: opt, pos, value: v, face, busy: tt + tb, what: "convert", note: format!("[over={over:.1} asked={asked:.1} pulled={pulled:.1} m_share={m_share:.2} m_run={m_run:.2} have={have:.0} cap={cap:.0} m={m:.2}]"), from: 0.0 });
                continue;
            }
            let er = energy_rate(d, g);
            if er > 0.0 && d.weapons.is_empty() && !d.factory {
                // on land round our start; a tidal generator where it can stand, the nearest such water to the builder
                let water = self.tide_sites.iter().find(|t| t.0 == opt).map(|t| &t.1);
                let (at, radius) = match water {
                    // the nearest stand still free: the nearest one is taken by our first generator, and searched round
                    // it within one footprint the next found no site (rs219, rs220: one Tidal each all game, `nosite=armtide` in the picks after it)
                    Some(pts) => match pts
                        .iter()
                        .filter(|p| g.can_build_at(opt, **p, 0))
                        .min_by(|a, b| a.d2(&o.pos).total_cmp(&b.d2(&o.pos)))
                    {
                        Some(&p) => (p, (d.xsize.max(d.zsize) * 8) as f32),
                        None => {
                            // which step refused the pond, logged: the commander found no Tidal site at 0:00-0:17 while the
                            // Hooked winners' commanders built there at 0:27-1:12 (rs244 `nosite=armtide` at f=0 and f=510
                            // with `[ANV-TIDE] armtide can stand at 4 points`)
                            g.log(&format!(
                                "[ANV-TIDE] f={} u={bid} {} no stand of {} buildable now",
                                g.frame,
                                d.name,
                                pts.len()
                            ));
                            self.site_miss.borrow_mut().insert(opt);
                            continue;
                        }
                    },
                    None => (
                        self.home,
                        b.build_distance
                            .max(b.speed * (h - self.build_secs(eco, b.build_speed, d)).max(0.0)),
                    ),
                };
                // a stand in the water is the site: the engine took the whole footprint there (`can_build_at` above). Its
                // search round it kept the gap our labs' units need to pass between buildings, and next to our first
                // Tidal it found none in the pond all game (rs259 f=2550, rs261: `stand (1544,1064) buildable, the
                // engine's site search r=48 found none`, one Tidal each). No lane of ours runs through the pond (lanes
                // are our labs' doors, on land), and the Hooked winner on our start packed two Tidals there with its
                // commander at 0:54 and 1:20 (1415ee, TM_SlickLikeVik)
                let found = if water.is_some() {
                    Some(at)
                } else {
                    self.site(g, opt, at, radius)
                };
                let Some(pos) = found else {
                    if water.is_some() {
                        g.log(&format!(
                            "[ANV-TIDE] f={} u={bid} {} stand ({:.0},{:.0}) buildable, the engine's site search r={radius:.0} found none",
                            g.frame, d.name, at.x, at.z
                        ));
                    }
                    continue;
                };
                let tt = self.travel_secs(g, b, o.pos, pos);
                let tb = self.build_secs(eco, b.build_speed, d);
                // energy lets our spending run only for the part of the shortage still open (the demand less the income,
                // what is being built and the stock spread over the time left); beyond it, it is worth what a converter
                // makes of it
                let left = (h - tt - tb).max(0.0);
                let short = eco.e_short(tt + tb, left);
                let useful = er.min(short);
                // (the frame's risk where it stands and the commander's are priced below, for every job alike)
                let v = (useful * eco.p_e + (er - useful) * eco.e_floor) * left - d.value(ev);
                // at face: the metal it lets be spent, one for one
                let ratio = if eco.dem_e > 0.0 {
                    eco.dem_m / eco.dem_e
                } else {
                    0.0
                };
                let face = (useful * ratio.max(eco.e_floor) + (er - useful) * eco.e_floor) * left
                    - d.value(ev);
                out.push(Pick {
                    def: opt,
                    pos,
                    value: v,
                    face,
                    busy: tt + tb,
                    what: "energy",
                    note: format!("[er={er:.1} short={short:.1}]"),
                    from: 0.0,
                });
                continue;
            }
            if d.builder && !d.factory && d.build_speed > 0.0 {
                // a construction turret is build power for a lab of ours in its reach: the lab makes more of the same
                // units, as a second lab would, for the turret's cost and without a lab's frame - the share of the lab's
                // draw its build power adds (rs106: 8 tier-1 labs, 4000 metal of frames, against BARb's one lab and 4
                // turrets; the option was never offered, a static builder fell through every case)
                let labs: Vec<(i32, Vec3)> = self
                    .world
                    .own
                    .values()
                    .filter(|q| {
                        q.done
                            && self
                                .def(q.def)
                                .is_some_and(|qd| qd.factory && qd.build_speed > 0.0)
                    })
                    .map(|q| (q.def, q.pos))
                    .collect();
                let mut best: Option<(f32, f32, Vec3, String, f32)> = None;
                for &(ld, lp) in &labs {
                    let Some(ldef) = self.def(ld) else { continue };
                    let Some(pos) = self.build_site(g, opt, lp, d.build_distance, 0) else {
                        continue;
                    };
                    // in reach: its build range to the lab's footprint edge
                    if pos.d2(&lp)
                        > d.build_distance + (ldef.xsize.max(ldef.zsize) * 8) as f32 / 2.0
                    {
                        continue;
                    }
                    let (ldm, _) = self.lab_draw(ldef);
                    let dm = ldm * d.build_speed / ldef.build_speed;
                    let tt = self.travel_secs(g, b, o.pos, pos);
                    if !tt.is_finite() {
                        continue;
                    }
                    let tb = self.build_secs(eco, b.build_speed, d);
                    let left = (h - tt - tb).max(0.0);
                    if left <= 0.0 {
                        continue;
                    }
                    // the metal it takes, as a lab's: the free flow first, then what our spending uses now, which no
                    // longer makes what our labs make of it
                    let owed: f32 = self
                        .world
                        .own
                        .values()
                        .filter(|q| !q.done)
                        .filter_map(|q| {
                            self.def(q.def).filter(|qd| !qd.mobile).map(|qd| {
                                qd.cost_m
                                    * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0)
                            })
                        })
                        .sum();
                    let inc = eco
                        .m_inc
                        .max(self.def(self.our_com).map(|c| c.make_m).unwrap_or(0.0));
                    let free = (inc + (eco.m_cur - owed) / left - eco.spend_m).max(0.0);
                    let disp = (dm - free).max(0.0).min(eco.spend_m);
                    let flow = dm.min(free + disp);
                    let e_ratio = if eco.dem_m > 0.0 {
                        eco.dem_e / eco.dem_m
                    } else {
                        0.0
                    };
                    let e_free =
                        (eco.e_inc + eco.e_cur / left - eco.dem_e).max(0.0) + disp * e_ratio;
                    let made = self.lab_output_value(
                        g,
                        eco,
                        ldef,
                        lp,
                        flow * left,
                        e_free * left,
                        tt + tb,
                        left,
                    );
                    // what it takes leaves our spending only once the turret works (tt + tb), with the same energy: valued
                    // from now, the kept units met the enemy early (force) while the turret's met it late, so the turret
                    // read as a loss whatever it added (rs206 f=1785: `nano:armnanotc v=-3686 made=7566 kept=10966`;
                    // f=4965 `made=4808 kept=6584`) - no Construction Turret before 16:13, as the lab bug (#139)
                    let kept = if disp > 0.0 {
                        self.lab_output_value(
                            g,
                            eco,
                            ldef,
                            lp,
                            disp * left,
                            e_free.min(disp * e_ratio) * left,
                            tt + tb,
                            left,
                        )
                    } else {
                        0.0
                    };
                    let v = made - kept - d.value(ev);
                    if best.as_ref().is_none_or(|x| v > x.0) {
                        best = Some((v, tt + tb, pos, format!("[lab={} bp={:.0}/{:.0} dm={dm:.1} free={free:.1} disp={disp:.1} made={made:.0} kept={kept:.0} left={left:.0}]", ldef.name, d.build_speed, ldef.build_speed), tt));
                    }
                }
                if let Some((v, busy, pos, note, _)) = best {
                    out.push(Pick {
                        def: opt,
                        pos,
                        value: v,
                        face: v,
                        busy,
                        what: "nano",
                        note,
                        from: 0.0,
                    });
                }
                continue;
            }
            if d.factory {
                // a lab is worth what it makes: the net value per metal of its best product, times the metal it turns
                // into products while it works - its draw, up to the income nobody else spends plus the stock it drains
                let (dm, de) = self.lab_draw(d);
                let place = o.pos.lerp(
                    &self.enemy_home,
                    b.build_distance / o.pos.d2(&self.enemy_home).max(1.0),
                );
                // a frame of this lab we already started is the job: the builder resumes it (a build order on the frame
                // builds it on) and only what is left of it is still to pay. Every new site priced the whole lab afresh
                // and the frames already up counted for nothing, so 53 Bot Lab, 8 Vehicle Plant and 17 Hovercraft
                // Platform frames were left at 0-7% to decay, 35 of them in 9-12 min with metal at 0 (rs087)
                let frame = self
                    .world
                    .own
                    .values()
                    .filter(|q| !q.done && q.def == opt)
                    .map(|q| (q.pos, (q.hp / d.health.max(f32::EPSILON)).clamp(0.0, 1.0)))
                    // and a frame another builder is on its way to place: it is the lab already, at nothing done. Seen
                    // only once placed, the builder walking to it 266 s off left the lab unbegun, and the next builder
                    // began a second Advanced Vehicle Plant 90 frames later (rs259 f=30960 #21447 at (2152,1416), f=31050
                    // #25767 at (968,728)); four were begun on 14-24 income, two never finished. The Hooked winners
                    // built one advanced lab each (f644ae, 1415ee)
                    .chain(
                        self.claims
                            .iter()
                            .filter(|c| c.0 == opt && c.2 != bid)
                            .map(|c| (c.1, 0.0)),
                    )
                    .min_by(|x, y| x.0.d2(&o.pos).total_cmp(&y.0.d2(&o.pos)));
                // the sites: about the builder, and about home - where the commander works and the first fighters stand.
                // Searched about the builder alone, the commander's walk chose the place: it built the corner extractor
                // first and the Bot Lab went up there, 1150 from home, and died to the first two Instigators at 2:32
                // while the commander built at home (rs163; at 0:00 the site by home `lab:armlab@2384,1408 v=3966`, at
                // 0:49 only the corner `@2864,272 v=3171` was in the list)
                let sites: Vec<(Vec3, f32, String)> = match frame {
                    Some(f) => vec![(f.0, f.1, String::new())],
                    None => {
                        let at_home = self.home.lerp(
                            &self.enemy_home,
                            b.build_distance / self.home.d2(&self.enemy_home).max(1.0),
                        );
                        let mut v: Vec<(Vec3, f32, String)> = Vec::new();
                        for c in [place, at_home] {
                            let t_site = TimeOnDrop::new(self, "lab.site");
                            let found = self.lab_site(g, opt, c, b.build_distance * 4.0);
                            drop(t_site);
                            let Some((p, facing, note)) = found else {
                                continue;
                            };
                            if v.iter().any(|x| x.0.d2(&p) < 1.0) {
                                continue;
                            }
                            let mut faced = self.lab_facing.borrow_mut();
                            if let Some(e) = faced.iter_mut().find(|e| e.0.d2(&p) < 1.0) {
                                e.1 = facing;
                            } else {
                                faced.push((p, facing));
                            }
                            v.push((p, 0.0, note));
                        }
                        v
                    }
                };
                for (pos, done_part, lab_note) in sites {
                    let cost_left = d.value(ev) * (1.0 - done_part);
                    let tt = self.travel_secs(g, b, o.pos, pos);
                    // built with the help of every builder that has no job of its own: those help the nearest unfinished
                    // building (help), as a player puts every spare constructor on the advanced lab (rs078:
                    // `lab:armalab@2712,2664 ... left=11` at one builder's pace with metal banked 1596-2349 at 11-13 min and
                    // 26 builders; BARb's advanced lab at 13:39)
                    let spare: f32 = self
                        .world
                        .own
                        .values()
                        .filter(|q| {
                            q.done
                                && q.id != bid
                                && !self.army.has(q.id)
                                && matches!(q.job, Job::None | Job::Assist(_))
                        })
                        .filter_map(|q| self.def(q.def).filter(|qd| qd.builder && qd.mobile))
                        .map(|qd| qd.build_speed)
                        .sum();
                    let tb = self.build_secs(eco, b.build_speed + spare, d) * (1.0 - done_part);
                    let left = (h - tt - tb).max(0.0);
                    let inc = eco
                        .m_inc
                        .max(self.def(self.our_com).map(|c| c.make_m).unwrap_or(0.0));
                    // one balance: the stock spread over the time left joins the income before what is already spent comes
                    // off, so a lab that already drains the stock leaves none of it to another
                    // (the labs we have draw what their own picks cost - already in what is spent: a lab making Pawns
                    // does not spend what its costliest unit would; rs028 banked 1100-3000 metal with two labs at 48 m/s)
                    // (a lab done past the horizon makes nothing within it: no stock is spread over no time)
                    if left <= 0.0 {
                        continue;
                    }
                    // the metal still owed to our unfinished buildings is spoken for: a frame waits for its builder to come
                    // back, and a builder that left (a raid) cuts the spend without freeing what the frame still needs
                    // (rs082: builders fleeing two raiders cut spend 15.0 -> 4.8, `free=7.9 disp=0.0`, and 11 lab frames
                    // went up 3:12-4:05 - 8 Aircraft Plants - one of them finished)
                    let owed: f32 = self
                        .world
                        .own
                        .values()
                        .filter(|q| !q.done)
                        .filter_map(|q| {
                            self.def(q.def).filter(|qd| !qd.mobile).map(|qd| {
                                qd.cost_m
                                    * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0)
                            })
                        })
                        .sum();
                    let free = (inc + (eco.m_cur - owed) / left - eco.spend_m).max(0.0);
                    // beyond the free metal it can take what our spending uses now, as a player moves the metal from the
                    // tier-1 lab to the advanced one: that metal then no longer makes what it makes now (pM a metal); it
                    // pays where the lab makes more of it (rs080: armalab `free=0.0 made=-0` in every pick 10-15 min with
                    // all income spent, v=-2859; no advanced lab, no Moho all game)
                    // a lab like one we have (built or under way) makes the same units of the same metal: moving our metal to it
                    // gains nothing, so it pays only from what our labs leave unspent. Valued on the moved metal, the gap
                    // between the two was its place and the constructor counted on one side, and a second Bot Lab
                    // (rs242 f=8955 `free=2.9 disp=4.4`) and a second Advanced Vehicle Plant (f=106905 `free=0.0 disp=19.7
                    // made=127938 kept=101688`) went up with income stuck at 41.9 and 4-5 of 6-7 labs idle; no Hooked
                    // winner built two of one lab before 8:49 (1415ee: Bot Lab, Aircraft Plant, Bot Lab)
                    let twin = self.world.own.values().any(|q| {
                        self.def(q.def)
                            .is_some_and(|qd| qd.factory && qd.name == d.name)
                    });
                    // - and no more than our income and store can pay over that time: the spending of the moment is the
                    // store going into the first lab, gone with it (rs249 f=1080: `spend=30.0 mInc=2.0`, a Hovercraft
                    // Platform at 0:37 credited with `disp=9.1` a second, `v=1229`; begun, 74% paid, left to decay)
                    let disp = if twin {
                        0.0
                    } else {
                        (dm - free)
                            .max(0.0)
                            .min(eco.spend_m)
                            .min(eco.m_inc + eco.m_cur / left.max(f32::EPSILON))
                    };
                    let flow = dm.min(free + disp);
                    // and the units need their energy too: what our income and store leave over after what is drawn now,
                    // plus what the moved spending drew (no converter turns the free metal into energy)
                    let e_ratio = if eco.dem_m > 0.0 {
                        eco.dem_e / eco.dem_m
                    } else {
                        0.0
                    };
                    let e_free =
                        (eco.e_inc + eco.e_cur / left - eco.dem_e).max(0.0) + disp * e_ratio;
                    let made = self.lab_output_value(
                        g,
                        eco,
                        d,
                        pos,
                        flow * left,
                        e_free * left,
                        tt + tb,
                        left,
                    );
                    if free < dm && flow * left > 0.0 {
                        lab_rate = lab_rate.max((made + flow * left) / (flow * left));
                    }
                    // the moved metal no longer makes what our labs make of it now: the best of them, with that metal and
                    // its energy over the same time (rs081: the moved metal valued at pM=1.00, as if our Bot Lab made
                    // nothing of it - a second and third Bot Lab at 4:02 and 4:44 took the first one's 7.3 metal/s, made
                    // 3490-5873 'over' it, and the army stood at 0 against 1174-1348)
                    let kept = if disp > 0.0 {
                        let labs: Vec<(i32, Vec3)> = self
                            .world
                            .own
                            .values()
                            .filter(|q| q.done && self.def(q.def).is_some_and(|qd| qd.factory))
                            .map(|q| (q.def, q.pos))
                            .collect();
                        labs.iter()
                            .filter_map(|&(ld, lp)| {
                                self.def(ld).map(|ldef| {
                                    self.lab_output_value(
                                        g,
                                        eco,
                                        ldef,
                                        lp,
                                        disp * left,
                                        e_free * left,
                                        tt + tb,
                                        left,
                                    )
                                })
                            })
                            .fold(0.0, f32::max)
                    } else {
                        0.0
                    };
                    // the moved metal leaves our lab only once the new one is done (tt + tb): until then our lab spends it,
                    // so both are valued over that same window, and with the same energy: the free energy is the
                    // economy's, which our lab draws as well as a new one (given to the new lab alone, it made more units
                    // of the same metal). Valued from now, the metal our lab spends before the armies
                    // meet was force while the new lab's later share was metal at pM, and the delay itself read as a gain
                    // (rs206 f=3660: a second Bot Lab at pM=14.04, `free=0.0 disp=7.3 made=70854 kept=62389`, while the
                    // first one's metal at 4/s already went to Construction Bots; the winners add build power there)
                    let v = made - kept - cost_left;
                    // at face, metal at 1: the job's record prices pM (`worth / drawn` of the jobs under way), so a lab valued
                    // at pM fed pM itself (rs085: `pM=10.56` at 23:00 with metal stalled and 183 energy/s wasted, extractors
                    // at v=36404 and a converter at 154)
                    let fe = Eco {
                        p_m: 1.0,
                        ..eco.clone()
                    };
                    let face = if eco.p_m > 1.0 {
                        let made_f = self.lab_output_value(
                            g,
                            &fe,
                            d,
                            pos,
                            flow * left,
                            e_free * left,
                            tt + tb,
                            left,
                        );
                        let kept_f = if disp > 0.0 {
                            self.world
                                .own
                                .values()
                                .filter(|q| q.done)
                                .filter_map(|q| {
                                    self.def(q.def).filter(|qd| qd.factory).map(|ldef| {
                                        self.lab_output_value(
                                            g,
                                            &fe,
                                            ldef,
                                            q.pos,
                                            disp * left,
                                            e_free * left,
                                            tt + tb,
                                            left,
                                        )
                                    })
                                })
                                .fold(0.0, f32::max)
                        } else {
                            0.0
                        };
                        made_f - kept_f - cost_left
                    } else {
                        v
                    };
                    // the lab is planned once it would pay fed in full: the extractors that feed it are worth its draw
                    // (an extractor and the lab that spends it are one decision - neither pays without the other)
                    if v > 0.0
                        || (flow < dm
                            && self.lab_output_value(
                                g,
                                eco,
                                d,
                                pos,
                                dm * left,
                                e_free * left,
                                tt + tb,
                                left,
                            ) > d.value(ev))
                    {
                        planned = planned.max(dm);
                        if de > planned_e.1 {
                            planned_e = (dm, de);
                        }
                    }
                    let note = format!("[{lab_note} frame={done_part:.2} bp={:.0} free={free:.1} owed={owed:.0} disp={disp:.1} kept={kept:.0} dm={dm:.1} left={left:.0} eFree={e_free:.1} made={made:.0} stakes={:.0} us={:.0} en={:.0}]", b.build_speed + spare, super::army::stakes_of(self), self.our_force().strength(), self.enemy_force().strength());
                    out.push(Pick {
                        def: opt,
                        pos,
                        value: v,
                        face,
                        busy: tt + tb,
                        what: "lab",
                        note,
                        from: 0.0,
                    });
                }
            }
        }
        // the metal an extractor brings is worth its best use: what our spending makes of it now (pM), or what the
        // lab held back by metal would make of it
        // - but only the metal something will spend: what our spenders draw beyond the income, the best lab worth
        // building included, plus the room left in the store; metal nothing spends is worth nothing (a player builds
        // the lab once the extractors bring what it can turn into units, not a tenth extractor)
        self.job_time("options", &mut tj);
        let price = eco.p_m.max(lab_rate);
        let want = (eco.dem_m + planned - eco.m_inc).max(0.0);
        let room = (eco.m_sto - eco.m_cur).max(0.0);
        // what it costs is metal too, worth the same price: priced at 1 while its yield was priced at pM, a spot's risk
        // shrank next to its gain as metal ran short (rs112 f=5355: pM=14.01, `mex:armmex@32,1952 v=508256` on BARb's own
        // corner against `@1976,1272 v=205376`, and the constructors' choice flipped spot to spot every 15 frames as pM
        // went from 1 to 14 and back; one extractor until 5:15)
        for (i, m, e, cost, left) in mexes {
            out[i].value = (m.min(want * left + room) - cost) * price + e;
        }
        // a tower keeps that metal (the extractors' income behind it) and costs metal: at the same price, or an extractor
        // priced at pM always outranks the tower that would keep it (rs138 f=3465, pM=65: `tower:armllt v=1063 covers=6`
        // under `mex:armmex@1096,1272 v=67270`; the Grunts then killed 4 extractors and the lab 2:28-5:03)
        for i in towers {
            out[i].value *= price;
            out[i].face *= price;
        }
        // energy is short of the lab we are about to build too: a player puts up the energy a lab will draw with the lab,
        // as one move - its draw joins the shortage, each energy of it worth the metal it lets the lab spend (rs120 at
        // 0:13: `energy:armsolar v=1557 [er=20.0 short=15.1]` beat the Tidal Generator, its 80/s capped at a shortage
        // without the Bot Lab's ~82/s; energy at 0 at 2:00 with 737 metal banked. The winners on Hooked build the Tidal
        // with the lab: 1415ee.. TM_SlickLikeVik Tidal 46 s, Bot Lab 54 s, Tidal 72 s; f2b2c4.. thompha Tidal 27 s, lab
        // 38 s, Tidal 70 s - both by the pond)
        if planned_e.1 > 0.0 {
            let per_e = planned_e.0 / planned_e.1;
            for p in out.iter_mut().filter(|p| p.what == "energy") {
                let Some(pd) = self.def(p.def) else { continue };
                let er = energy_rate(pd, g);
                let left = (h - p.busy).max(0.0);
                // - but a lab draws energy only at the pace metal lets it build (a shortage slows each job by one share,
                // engine rule, sim.rs): its energy is the full draw at the share of its metal draw that the income beyond
                // what is spent, and the stock over the time, cover. At full draw, 2 metal/s made the Bot Lab's 129 e/s
                // all wanted, and three Tidals went up before the first extractor (rs132 f=0: Tidal `v=12399
                // [lab_e=129.4 short_lab=129.4]` against the extractor 11 s away at 4600; energy wasted at 140-213/s in
                // minutes 1-5 with metal stalled)
                let fed = (((eco.m_inc - eco.dem_m).max(0.0) + eco.m_cur / left.max(f32::EPSILON))
                    / planned_e.0.max(f32::EPSILON))
                .min(1.0);
                let lab_e = planned_e.1 * fed;
                let (now, with) = (
                    eco.e_short(p.busy, left),
                    eco.e_short_with(p.busy, left, lab_e),
                );
                let more = er.min(with) - er.min(now);
                if more > 0.0 {
                    let add = more * (per_e * price - eco.e_floor).max(0.0) * left;
                    p.value += add;
                    p.face += more * (per_e - eco.e_floor).max(0.0) * left;
                    p.note.push_str(&format!(
                        "[lab_e={lab_e:.1} of {:.1} fed={fed:.2} short_lab={with:.1}]",
                        planned_e.1
                    ));
                }
            }
        }
        // every other job of the commander puts the game where it is built: priced as its extractors are, at the whole
        // army's share for the part of the trip and build an enemy can be there (rs075: it died picking
        // `radar:armrad@4288,3696` and `lab:armhp@3792,2880`, 2200-2700 out, neither job carrying any risk)
        // - but it leaves a job once an enemy shows closing in (safety), so it dies only if the enemy is on it before it is
        // back at cover (home, or the army): the part of the enemy's approach shorter than the commander's way to cover
        // (rs077: `lab:armap@1168,3512 ... [com_risk=4821]` 460 from home, no enemy within 2570, and from 14:00 none of
        // its jobs was worth doing)
        // and the frame itself: what goes up where an enemy is before it is done is lost at the share of a raid there we
        // don't win, as an extractor's yield is (rs083: an Aircraft Plant frame put up 8 times 3:11-3:45 beside
        // Instigator #20370, `lab:armap@2336,2888 v=3071 ... en=227`, each one killed)
        for p in out.iter_mut().filter(|p| p.what != "mex") {
            let Some(pd) = self.def(p.def) else { continue };
            // a site under a tower of theirs is lost at once and until the tower dies, as an extractor's is (`tw=`): the
            // raid share left it open (rs133: 91 Tidal frames at the pond under a Guard, `won=0.41-0.67`, 4:32-10:00)
            let towered = self.tower_covers(p.pos, pd);
            let reach = if towered {
                0.0
            } else {
                (ready + p.pos.d2(&self.enemy_home) / raider.max(f32::EPSILON))
                    .min(self.foe_reach(g, p.pos))
            };
            // the raid standing there when it can first be there (raid_first, as every spot's risk reads it)
            let (raid, en_raid, _) = self.raid_first(g, p.pos, ready, raider);
            // the frame's health when the raid reaches it: the share of its build done by then (the build starts once the
            // builder is there, `busy` less the build time)
            let tb = self.build_secs(eco, b.build_speed, pd).max(f32::EPSILON);
            let done = ((reach - (p.busy - tb)) / tb).clamp(0.0, 1.0);
            let won = if towered {
                0.0
            } else {
                self.spot_held(
                    p.pos,
                    pd,
                    &raid,
                    en_raid,
                    whole,
                    Some((pd.health * done, pd.health / tb)),
                    Some(bid),
                    None,
                )
            };
            // a frame that dies makes nothing either: what it would make (the job's value plus its cost) is had only
            // where it stands
            // a frame pays nothing before it is done: a foe that arrives before then takes all of it, not the share of the
            // build time it is there (that share is an extractor's, which yields until it dies). Priced by the share, a lab
            // frame beside a Grunt kept 2368 of its value (rs088 f=10710: `lab:armlab v=2368 [frame_risk=4470 won=0.00]`)
            // and about 20 lab frames went up in 30 s after our Bot Lab died at 5:55, none finished
            // - but a frame that dies is gone only until the place is ours again: the raid that killed it still has the
            // fight there to win, and once we win it back the job is put up again. Its cost is lost in full; what it would
            // make is lost for the time until it is retaken and rebuilt, and in full only at the share of that fight we
            // don't win. Lost for good, every low-health frame read as gone even beside the commander at home (rs117:
            // `armwin@2888,168 v=-92 [frame_risk=3152 won=0.00]` 100 elmos from our start, Wind health 196; Converter
            // `armmakr@2888,168 v=-115 [over=80.3 m=1.00][frame_risk=1937 won=0.00]`, health 167: no Wind and no
            // Converter all game while energy stalled minutes 4-10 and was wasted at 93-153/s in minutes 12-14)
            let (back, again) = self.retake(p.pos, &raid, whole);
            // - under a tower the place is not won back by beating a raid: each frame dies at once, again and again, until
            // the tower itself is killed, which is the army's job (its attack on the tower), not this one's. The retake there
            // read the raid alone, so most of the value survived and 14 Tidal frames went up at the pond under a Guard 442
            // off, each killed within 0.4 s, none finished (rs144 3:07-4:30: `v=12171 ... short=34.8 frame_risk=10942
            // won=0.00`; rs143 the same at tw=1, v up to 17k)
            let gone = if towered {
                1.0
            } else {
                (1.0 - again) + again * ((back + p.busy) / h.max(f32::EPSILON)).min(1.0)
            };
            let lost = (pd.value(self.defs.e_per_m) + p.value.max(0.0) * gone).max(0.0)
                * (1.0 - won)
                * if reach < p.busy { 1.0 } else { 0.0 };
            p.value -= lost;
            p.face -= lost;
            p.note.push_str(&format!(
                "[frame_risk={lost:.0} won={won:.2} back={back:.0} again={again:.2} tw={}]",
                towered as u8
            ));
            // a lab done before the raid comes still meets it, standing: it is kept at the share of that fight won by
            // what is there in time - and the commander is then at its work, by home, not beside the site it stands at
            // while it weighs the job. The frame risk above prices only a raid before the lab is done, so a lab 1150
            // from home read as safe and died to the first two Instigators at 2:32, a minute after it was done (rs163:
            // `lab:armlab@2864,272 v=3171 ... en=342`, our first Pawn at 3:00)
            // - whenever the raid comes: a frame the commander puts up beside it is held while it builds (`won=1.00`
            // above) and still stands alone once the commander walks home (rs164 0:49: `lab:armlab@2864,272 v=3171
            // [frame_risk=0 won=1.00]`, the raid read as coming before the lab was done, so no standing risk; base razed
            // by 6:00)
            // - and so does every building that yields while it stands: a Converter, a Solar, a Construction Turret pay
            // over time as the lab does and die to the same raid once done. Given the frame risk alone, a finished one
            // read as safe for good: 13 Converters went up 2:08-14:00 at the base edge and the pond with no ground force
            // of ours by them (rs206 f=4740: `convert:armmakr@2536,1464 v=9264 [frame_risk=1312 won=0.00]`), one
            // killed by a Grunt at 4:07, the pond's at 14:20. A tower is left out: its own fight is its value.
            if p.what != "tower" {
                let up = if towered {
                    0.0
                } else {
                    self.lab_held(g, p.pos, pd, &raid, en_raid, whole, reach)
                };
                let lost_up =
                    (pd.value(self.defs.e_per_m) + p.value.max(0.0) * gone).max(0.0) * (1.0 - up);
                p.value -= lost_up;
                p.face -= lost_up;
                p.note
                    .push_str(&format!("[up_risk={lost_up:.0} up={up:.2}]"));
            }
            // and the builder putting it up, as at an extractor: what comes for the frame comes for it, and it dies at its own
            // health, not the frame's (the commander's is com_risk below). Without it a Construction Bot was sent back to the
            // site the safety check had just pulled it off, every 6-18 frames (rs140 17:25: `armck #326 leave ... dps_in=81
            // t_die=9.4 [corraid#27203]`, 5 frames on `tower:armllt@2112,1904 v=4683 [frame_risk=0 won=1.00]`); 19 Sentry
            // frames left to decay 12:36-19:13 and the far extractor down 10 minutes
            if !b.commander {
                let own = if towered {
                    0.0
                } else {
                    self.spot_held(p.pos, b, &raid, en_raid, whole, None, None, None)
                };
                let risk = self.at_stake(g, eco, b) * (1.0 - own) * exposure(reach, p.busy);
                p.value -= risk;
                p.face -= risk;
                p.note
                    .push_str(&format!("[b_risk={risk:.0} b_won={own:.2}]"));
            }
        }
        if b.commander {
            let stake = self.at_stake(g, eco, b);
            let hold = self.com_hold();
            for p in out.iter_mut().filter(|p| p.what != "mex") {
                let (risk, on_way, pts, _, _) = self.com_risk(
                    g,
                    b,
                    o.def,
                    o.pos,
                    p.pos,
                    p.busy,
                    stake,
                    hold,
                    (ready, raider),
                );
                p.value -= risk;
                p.face -= risk;
                p.note
                    .push_str(&format!("[com_risk={risk:.0} way={on_way:.2} pts={pts}]"));
            }
        }
        // the way there: a builder walking through a tower's reach is shot for the time it is in it, and stands in it
        // while it builds when the site is covered (rs111: the commander sent to a Tidal Generator in Hooked's pond past
        // Guard #3259, seen since f=7350; the site itself was out of the Guard's reach, `energy:armtide@1560,1032 held=0.98`,
        // and it died there at 5:01 with our army 770 against 454)
        if b.speed > 0.0 {
            let stake = self.at_stake(g, eco, b);
            let mine = self.priced(b, eco);
            for p in out.iter_mut() {
                let (secs, dmg, n) = self.route_fire(
                    g,
                    b,
                    o.pos,
                    p.pos,
                    p.busy - self.travel_secs(g, b, o.pos, p.pos),
                );
                if dmg <= 0.0 {
                    continue;
                }
                let risk = if dmg >= b.health {
                    stake
                } else {
                    mine * dmg / b.health.max(f32::EPSILON)
                };
                p.value -= risk;
                p.face -= risk;
                p.note.push_str(&format!(
                    "[route_fire={risk:.0} secs={secs:.1} dmg={dmg:.0} pts={n}]"
                ));
            }
        }
        // one site per lab, the better one once every risk is in: a player builds the lab once, at the better place.
        // Two sites of one lab read as two labs to the order search, which planned both and put energy first (rs164 and
        // rs165 0:50: `lab@2864,272` and `lab@2384,1408` in one order, `energy@2536,1368 first`; no lab until 6:26)
        let mut keep = vec![true; out.len()];
        for i in 0..out.len() {
            if out[i].what == "lab"
                && out
                    .iter()
                    .any(|q| q.what == "lab" && q.def == out[i].def && q.value > out[i].value)
            {
                keep[i] = false;
            }
        }
        // the dropped site goes into the kept one's note, so the log shows both places and why one won
        let dropped: Vec<(i32, String)> = out
            .iter()
            .zip(&keep)
            .filter(|(_, k)| !**k)
            .map(|(p, _)| {
                (
                    p.def,
                    format!(
                        "[other_site@{:.0},{:.0} v={:.0} {}]",
                        p.pos.x, p.pos.z, p.value, p.note
                    ),
                )
            })
            .collect();
        let mut k = keep.into_iter();
        out.retain(|_| k.next().unwrap_or(true));
        for (def, n) in dropped {
            if let Some(p) = out.iter_mut().find(|p| p.what == "lab" && p.def == def) {
                p.note.push_str(&n);
            }
        }
        // a job at a site out of reach takes for ever (`travel_secs` infinite, see [ANV-STUCK]): it is no job
        out.retain(|p| p.busy.is_finite() && p.value.is_finite());
        self.job_time("after", &mut tj);
        out
    }

    /// The fire a builder takes on its way from `from` to `to` and while it builds there `tb` seconds: for each enemy
    /// tower we know of that can hurt it, the stretch of the route inside the tower's reach (the engine's route; the
    /// straight line when the engine gives none) at the builder's speed. Returns (seconds under fire, damage, route
    /// points used, 0 for the straight line). A tower is looked at only when the route can touch its reach: a path of
    /// length l from a to b has every point p with |a-p| + |p-b| <= l.
    pub fn route_fire(
        &self,
        g: &Game,
        b: &Def,
        from: Vec3,
        to: Vec3,
        tb: f32,
    ) -> (f32, f32, usize) {
        let towers: Vec<(Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|t| !t.mobile && t.is_armed())
                    .map(|t| (e.pos, t.range_ground, self.defs.dps(t, b)))
            })
            .filter(|t| t.2 > 0.0)
            .collect();
        if towers.is_empty() {
            return (0.0, 0.0, 0);
        }
        let l = if b.path_type < 0 {
            from.d2(&to)
        } else {
            let _t = TimeOnDrop::new(self, "route_fire");
            self.path_len(g, b.path_type, from, to, b.build_distance)
                .unwrap_or(from.d2(&to))
        };
        let near: Vec<&(Vec3, f32, f32)> = towers
            .iter()
            .filter(|t| t.0.d2(&from) + t.0.d2(&to) - 2.0 * t.1 <= l)
            .collect();
        if near.is_empty() {
            return (0.0, 0.0, 0);
        }
        let route = self.walk_route(g, b.path_type, from, to, b.build_distance);
        let n = route.len();
        let route = if n >= 2 { route } else { vec![from, to] };
        let end = *route.last().unwrap_or(&to);
        let (mut secs, mut dmg) = (0.0f32, 0.0f32);
        for t in near {
            let mut inside = 0.0;
            for w in route.windows(2) {
                inside += chord(w[0], w[1], t.0, t.1);
            }
            let s = inside / b.speed.max(f32::EPSILON)
                + if end.d2(&t.0) <= t.1 {
                    tb.max(0.0)
                } else {
                    0.0
                };
            secs += s;
            dmg += s * t.2;
        }
        (secs, dmg, n)
    }

    /// What a lab at `pos` is worth for the `metal` it turns into units while it works: the best of putting it all into
    /// one fighter (the force it makes against the enemy putting the same metal into theirs, less the metal) or of the
    /// constructor it would make (that constructor's best job, less its cost).
    /// The lab works from `from` seconds on for `span` seconds: only the units out before the armies meet fight there
    /// (the share they move); the rest is the metal they take, at its price (rs051: 8 Bot Labs, each valued as if all
    /// it would make over the horizon stood at the next meeting).
    #[allow(clippy::too_many_arguments)]
    fn lab_output_value(
        &self,
        g: &Game,
        eco: &Eco,
        lab: &Def,
        pos: Vec3,
        metal: f32,
        energy: f32,
        from: f32,
        span: f32,
    ) -> f32 {
        let _t = TimeOnDrop::new(self, "lab.out");
        let ev = self.defs.e_per_m;
        let early = if span > 0.0 {
            ((self.meet_secs() - from) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // a lab makes a constructor and fighters of the rest of the metal, not one or the other: read as the better of
        // the two, the advanced lab's Advanced Construction Bot (Moho Mines) never counted beside its fighters, and its
        // fighters past the meeting were metal at pM exactly as the Bot Lab's (rs228: `made=19043 kept=19043`)
        let each = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile)
            .map(|d| {
                (
                    d.builder && !d.is_armed(),
                    if d.builder && !d.is_armed() {
                        // a constructor is paid from the same metal as a fighter: a lab whose free metal pays for none adds
                        // none (rs035: 14 labs, the later ones at free=0 each valued at a whole constructor's jobs). One
                        // constructor's jobs are the most it brings: a second would take the same best job
                        let by_m = metal / d.cost_m.max(f32::EPSILON);
                        let n = if d.cost_e > 0.0 {
                            by_m.min(energy / d.cost_e)
                        } else {
                            by_m
                        };
                        self.constructor_value(g, eco, lab, pos, d) * n.min(1.0)
                    } else if self.is_fighter(d) {
                        // the metal is what nobody else spends (the flow is capped there): it would sit in the store, worth
                        // itself while there is room - the lab is worth the force it makes of it beyond that. A unit takes its metal and its
                        // energy: as many are made as the scarcer of the two pays for
                        let by_m = metal / d.cost_m.max(f32::EPSILON);
                        let n = if d.cost_e > 0.0 {
                            by_m.min(energy / d.cost_e)
                        } else {
                            by_m
                        };
                        let used = n * d.cost_m;
                        // only as much as the store has room for would keep: the rest overflows, worth nothing unspent
                        let kept = used.min((eco.m_sto - eco.m_cur).max(0.0));
                        let ne = n * early;
                        // none made before the meeting moves no share: the metal alone (as constructor_value's `worth`)
                        let force = if ne > 0.0 {
                            self.force_value(d, ne, ne * d.value(ev))
                        } else {
                            0.0
                        };
                        force + (used - ne * d.cost_m) * eco.p_m - kept
                    } else {
                        f32::MIN
                    },
                )
            });
        let (mut cons, mut fight) = (f32::MIN, f32::MIN);
        for (is_cons, v) in each {
            if is_cons {
                cons = cons.max(v);
            } else {
                fight = fight.max(v);
            }
        }
        match (cons > f32::MIN, fight > f32::MIN) {
            (true, true) => fight + cons.max(0.0),
            (true, false) => cons,
            (false, _) => fight,
        }
    }

    /// An armed enemy with a finished building or a constructor of ours (other than `me`) in its reach: it stands at what
    /// it fires on, so a fight with it comes to us at any speed (rs203 f=4605-4631, rs204 f=4620-4736, rs205 f=10470).
    /// Its reach is its range plus what it moves between two shots: a raider strafing between our Solars fires on one
    /// after another, and at its range alone it read as a faster foe moving on while the commander held 64-214 off each
    /// one an Incisor burnt (rs214 2:30-4:28: `fight ... corgator#10230:94@323` then `hold`, 8 Solars lost). And only a
    /// building the commander (`me` at `from`, as `md`) reaches before it is down (its hp over the raider's dps on it):
    /// one it gets to after saves nothing and the raider has moved on (rs215 f=10245: a Grunt 1856 off read as on ours
    /// and walked to for 17 s, no job built, while the extractor and Construction Bot it fired on were lost anyway)
    fn at_ours(&self, e: &crate::world::Enemy, me: i32, from: Vec3, md: &Def) -> bool {
        self.def(e.def).is_some_and(|ed| {
            let close = (from.d2(&e.pos) - md.range_ground).max(0.0) / md.speed.max(f32::EPSILON);
            let between = ed
                .weapons
                .iter()
                .filter(|w| !w.manual && w.damages.iter().any(|d| *d > 0.0))
                .map(|w| w.reload)
                .fold(0.0f32, f32::max);
            ed.is_armed()
                && ed.mobile
                && self.world.own.values().any(|b| {
                    b.done
                        && b.id != me
                        && b.pos.d2(&e.pos) <= ed.range_ground + ed.speed * between
                        && self.def(b.def).is_some_and(|bd| {
                            let hp = if b.hp > 0.0 { b.hp } else { bd.health };
                            (!bd.mobile || bd.builder)
                                && close <= hp / self.dps_vs(ed, &[(b.def, 1.0)]).max(f32::EPSILON)
                        })
                })
        })
    }

    /// Damage per second a unit took over the last army tick, and from whom (the attackers we know of).
    fn fire_on(&self, g: &Game, o: &crate::world::Own) -> (f32, Vec<i32>) {
        let span = (2 * SLOW) as f32 / FPS;
        let recent: Vec<&(i32, f32, i32)> = o
            .hits
            .iter()
            .filter(|h| g.frame - h.0 <= 2 * SLOW)
            .collect();
        let dps = recent.iter().map(|h| h.1).sum::<f32>() / span;
        let mut who: Vec<i32> = recent
            .iter()
            .map(|h| h.2)
            .filter(|a| self.world.enemies.contains_key(a))
            .collect();
        who.sort_unstable();
        who.dedup();
        (dps, who)
    }

    /// The share of an enemy's fire that falls on our unit `me` at `from`: all of it, unless it is busy at a building or
    /// constructor of ours (`at_ours`); then its shots are spread over what of ours stands in its reach, `me` among them. Read
    /// as all on the commander, three Thuds razing our lab read `dps_in=656` against the 30 a second it lost, and it left the
    /// lab to them (rs217 f=13935-14850: hp 3700 -> 3029 in 22 s)
    fn fire_share(&self, e: &crate::world::Enemy, ed: &Def, me: i32, from: Vec3, md: &Def) -> f32 {
        if !self.at_ours(e, me, from, md) {
            return 1.0;
        }
        let n = self
            .world
            .own
            .values()
            .filter(|b| b.done && b.id != me && b.pos.d2(&e.pos) <= ed.range_ground)
            .count();
        1.0 / (n + 1) as f32
    }

    pub fn under_fire(&self, g: &Game, o: &crate::world::Own) -> bool {
        self.fire_on(g, o).0 > 0.0
    }

    /// What is left of the frame the builder `o` stands at, in seconds at its own build power: none when it builds
    /// nothing or is not there yet (safety's threat: a raider that gets there later finds the frame done)
    pub fn frame_left(&self, o: &crate::world::Own, d: &Def) -> Option<f32> {
        match o.job {
            Job::Build { def, pos } => self.def(def).and_then(|bd| {
                self.world
                    .own
                    .values()
                    .filter(|q| {
                        !q.done
                            && q.def == def
                            && q.pos.d2(&pos) <= (bd.xsize.max(bd.zsize).max(1) * 8) as f32
                    })
                    .map(|q| {
                        let part = (q.hp / bd.health.max(f32::EPSILON)).clamp(0.0, 1.0);
                        bd.build_time * (1.0 - part) / d.build_speed.max(f32::EPSILON)
                    })
                    .next()
                    .filter(|_| {
                        o.pos.d2(&pos) <= d.build_distance + (bd.xsize.max(bd.zsize) * 8) as f32
                    })
            }),
            _ => None,
        }
    }

    /// What threatens a builder: the fire it takes, or, not hit yet, the armed enemies coming at it. Coming is what a
    /// player reads off the raider's heading: it is on its way when its line of travel passes within its reach of the
    /// builder ahead of it, and it gets there before the builder could reach cover (the nearest of our army or home).
    /// A player pulls the constructor when the raider shows, not when it fires (rs077: 45 of 47 constructors died within
    /// 60 s of a leave that began at t_die=0.2-6). Any heading with a part toward the builder was read as coming: in
    /// rs173 two Construction Bots 1400-2300 from a Grunt in BARb's half (blip #18578, read by its speed) left it 31
    /// times, each leave cut by the next job pick, and no extractor stood until 9:00 (`mex=0` at every ANV-CHECK).
    pub fn threat(&self, g: &Game, o: &crate::world::Own, army: &[Vec3]) -> (f32, Vec<i32>) {
        let (mut dps_in, mut who) = self.fire_on(g, o);
        if dps_in > 0.0 {
            return (dps_in, who);
        }
        let Some(d) = self.def(o.def) else {
            return (0.0, who);
        };
        let cover = army
            .iter()
            .chain(std::iter::once(&self.home))
            .map(|p| p.d2(&o.pos))
            .fold(f32::INFINITY, f32::min);
        let t_safe = cover / d.speed.max(f32::EPSILON);
        // the frame it stands at finishes in what is left of its build time at its own build power: a raider that gets
        // there later finds it done, and the builder leaves then. Left at once, the frame decays and the metal in it is
        // lost (rs183 2:20: three Construction Bots left frames 82-91% built for one Gator 981-1523 off, `t_die=8.1`, none
        // came back, one extractor at 3:00). A shortage slows the build; the frame's own progress shows the pace so far
        let finish = self.frame_left(o, d);
        for e in self.world.enemies.values().filter(|e| e.los || e.radar) {
            let Some(ed) = self
                .def(e.def)
                .filter(|ed| ed.mobile && ed.is_armed() && !ed.flies)
            else {
                continue;
            };
            let hit = self.defs.dps(ed, d);
            let reach = self.defs.range_vs(ed, d);
            let v = (e.vel.x * e.vel.x + e.vel.z * e.vel.z).sqrt();
            if hit <= 0.0 || v <= 0.0 {
                continue;
            }
            // the builder against the enemy's line of travel: how far ahead along it, and how far off it
            let (rx, rz) = (o.pos.x - e.pos.x, o.pos.z - e.pos.z);
            let along = (rx * e.vel.x + rz * e.vel.z) / v;
            let off2 = (rx * rx + rz * rz - along * along).max(0.0);
            if along <= 0.0 || off2 > reach * reach {
                continue;
            }
            // it fires from where its reach first touches the builder on that line
            let t_arrive =
                (along - (reach * reach - off2).sqrt()).max(0.0) / ed.speed.max(f32::EPSILON);
            if t_arrive <= t_safe && finish.is_none_or(|f| f >= t_arrive) {
                dps_in += hit;
                who.push(e.id);
            }
        }
        (dps_in, who)
    }

    /// A builder under fire does what a player does with it: it fights back if it kills what shoots it before it dies,
    /// else it leaves for the army (or home), and picks a job again once the fire stops. It dies in hp / the dps it
    /// takes; it kills in their hp / its dps on them (rs065: the commander stood 18 s on a lab while one Grunt took it
    /// from 3724 hp to 0; rs061: a Leveler killed it at base on a build - nothing ever read that it was hit)
    pub fn safety(&mut self, g: &mut Game) {
        let _scope = crate::tape::Scope::new("safety");
        let ids: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| {
                o.done
                    && !self.army.has(o.id)
                    && self
                        .def(o.def)
                        .is_some_and(|d| d.builder && !d.factory && d.mobile)
            })
            .map(|o| o.id)
            .collect();
        // the army as cover, as a player reads it: in groups. A member within its weapon's reach of a group's first fights
        // with it, so the group holds one place, its first unit's. Weighed member by member, every leave priced one walk
        // to each unit of the army, a new course each time: `path waypoint@safety` 4,764 and `path init@safety` 268 a
        // game minute at 19:00, the most of any part that grew with the units (rs275 replayed)
        let mut army: Vec<Vec3> = Vec::new();
        for o in self.army.members.iter().filter_map(|u| self.world.own.get(u)) {
            let reach = self.def(o.def).map_or(0.0, |d| d.range_ground);
            if !army.iter().any(|p| p.d2(&o.pos) <= reach) {
                army.push(o.pos);
            }
        }
        // cloak: who leaves under it this tick; the rest that wear it stop paying for it
        let mut hide: Vec<i32> = Vec::new();
        // under threat itself: no longer on a rescue (it fights or leaves as below)
        let mut threatened: Vec<i32> = Vec::new();
        let eco = self.eco(g);
        let ends = self.setup.modoption("deathmode").is_none_or(|m| m == "com");
        let everything: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| d.value(self.defs.e_per_m))
            .sum();
        for id in ids {
            let Some(o) = self.world.own.get(&id) else {
                continue;
            };
            let Some(d) = self.def(o.def) else { continue };
            let (mut dps_in, who) = self.threat(g, o, &army);
            if dps_in <= 0.0 {
                // a fight it took on holds while one of its foes is still there to fight: seen, and no farther off than
                // when the fight began. A raider weaving toward and away reads as a threat one tick and none the next,
                // and on the quiet tick the job pick sent the commander off to build (rs180 f=4320-4421: `fight` at
                // 4320 and 4350 against Incisor #16061 699 off, `build:armvp` at 4364, `build:armlab` at 4421, the
                // commander standing from 2:30 to 3:30 while that Incisor killed an extractor, two Construction Bots
                // and a Twilight). One moving off ends it: it is driven away, and following it is the chase that took the
                // commander 1100 from home (rs180 f=9090-10320)
                if let Some(foes) = self.engaged.get(&id) {
                    let on = foes.iter().any(|(f, d0)| {
                        self.world
                            .enemies
                            .get(f)
                            .is_some_and(|e| (e.los || e.radar) && e.pos.d2(&o.pos) <= *d0)
                    });
                    if on {
                        continue;
                    }
                    g.log(&format!(
                        "[ANV-SAFE] f={} {} #{id} fight over at ({:.0},{:.0})",
                        g.frame, d.name, o.pos.x, o.pos.z
                    ));
                    self.engaged.remove(&id);
                    g.stop(id);
                    if let Some(o) = self.world.own.get_mut(&id) {
                        if matches!(o.job, Job::Fight(_)) && !self.rescue.contains_key(&id) {
                            o.job = Job::None;
                            o.job_frame = g.frame;
                        }
                    }
                    continue;
                }
                // not under threat itself: an armed builder may go to a building of ours under fire
                if d.is_armed() {
                    let rate = self.rescue.get(&id).map_or(o.spend * o.vpm, |r| r.0);
                    let on = match (&o.job, self.rescue.get(&id)) {
                        (Job::Fight(p), Some(r)) => Some((*p, r.1.clone())),
                        _ => None,
                    };
                    let pick = self.rescue_target(g, o, d, rate, on);
                    let (pos, fighting, since) =
                        (o.pos, matches!(o.job, Job::Fight(_)), g.frame - o.job_frame);
                    let name = d.name.clone();
                    let my_speed = d.speed;
                    match pick {
                        Some((to, note, foes)) => {
                            if let Some(r) = self.rescue.get_mut(&id) {
                                r.1 = foes.clone();
                            }
                            if since >= SLOW || !fighting {
                                // straight at the raider it kills first while it is in sight or radar, else to the
                                // building; never a fight order: on one the commander stopped to repair a building
                                // beside it at every step and went 100 in 25 s, while a Grunt killed the Bot Lab 515
                                // off (rs175 f=4830-5600, `building=35` in the capture)
                                // a raider faster than us is not chased: it leaves when hit and the chase holds us
                                // away from both jobs; standing at the building drives it off as well (rs176 2:17-3:26:
                                // the commander after a Rover 146 elmo/s against its 30, 4 shots in 70 s, the half-built
                                // Hovercraft Platform left to decay)
                                let first = foes.first().copied().filter(|f| {
                                    self.world.enemies.get(f).is_some_and(|e| {
                                        (e.los || e.radar)
                                            && self
                                                .def(e.def)
                                                .is_some_and(|ed| ed.speed <= my_speed)
                                    })
                                });
                                let how = match first {
                                    Some(f) => {
                                        g.attack(id, f, 0);
                                        format!("attack #{f}")
                                    }
                                    None => {
                                        g.move_to(id, to, 0);
                                        "move".to_string()
                                    }
                                };
                                g.log(&format!(
                                    "[ANV-RESCUE] f={} {} #{id} at ({:.0},{:.0}) to ({:.0},{:.0}) {how} rate={rate:.1} {note}",
                                    g.frame, name, pos.x, pos.z, to.x, to.z
                                ));
                                self.rescue.insert(id, (rate, foes));
                                if !fighting {
                                    self.claims.retain(|c| c.2 != id);
                                }
                                if let Some(o) = self.world.own.get_mut(&id) {
                                    o.job = Job::Fight(to);
                                    o.spend = 0.0;
                                    o.job_frame = g.frame;
                                }
                            }
                        }
                        None => {
                            // the building is saved or lost: back to the jobs
                            if self.rescue.remove(&id).is_some() {
                                g.log(&format!(
                                    "[ANV-RESCUE] f={} {} #{id} done at ({:.0},{:.0})",
                                    g.frame, name, pos.x, pos.z
                                ));
                                g.stop(id);
                                if let Some(o) = self.world.own.get_mut(&id) {
                                    o.job = Job::None;
                                    o.job_frame = g.frame;
                                }
                            }
                        }
                    }
                }
                continue;
            }
            threatened.push(id);
            let hp = if o.hp > 0.0 { o.hp } else { d.health };
            let foes: Vec<&crate::world::Enemy> = who
                .iter()
                .filter_map(|a| self.world.enemies.get(a))
                .collect();
            // a faster foe chooses its distance, but where it stands now is measured: a weapon of ours that reaches it there
            // lands now. Read at the foe's own reach alone, a Leveler with 213 hp left, 293 off and inside the commander's
            // 300 laser, read `dps=0 t_kill=inf`, and the commander took its fire from 1887 hp to death without a shot
            // (rs263 f=12330-12570)
            let land = |e: &crate::world::Enemy, ed: &Def| -> f32 {
                let reach = if ed.mobile && ed.speed >= d.speed {
                    self.defs.range_vs(ed, d).min(e.pos.d2(&o.pos))
                } else {
                    0.0
                };
                self.defs
                    .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, reach)
            };
            let (mut their_hp, mut my_dps) = (0.0f32, 0.0f32);
            // and before it fires it walks into its reach of the nearest, under fire all the way (rs071: the commander
            // fought an Aggravator (corstorm) on t_kill=1.9 from hp 961 down to 214, the estimate never coming true)
            let mut run: f32 = 0.0;
            for e in &foes {
                if let Some(ed) = self.def(e.def) {
                    their_hp += self.world.enemy_hp(g, e, ed);
                    // one standing at a building or constructor of ours is closed on and every weapon lands, the D-gun too:
                    // read as choosing its distance, BARb's commander in our base was fought by our lasers alone
                    // (rs205 f=10470 `t_kill=172.3 dps=47` against `corcom#11289`, measured 92-154; it left at 0.34 hp)
                    my_dps += if self.at_ours(e, id, o.pos, d) {
                        self.defs
                            .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0)
                    } else {
                        land(e, ed)
                    } / foes.len() as f32;
                    // under fire only inside its reach: from where its reach begins (or where it stands, nearer) to
                    // ours. Walked from where it stood, the whole gap was paid: one Grunt still 50 s off on radar read
                    // `t_kill=53.3 taken=3946` against hp 3700 and the commander left its lab-side job at 1:42 (rs171
                    // f=3075, `hold ... t_kill=4.2` once it was there)
                    run = run.max(
                        (e.pos.d2(&o.pos).min(self.defs.range_vs(ed, d)) - d.range_ground).max(0.0)
                            / d.speed.max(f32::EPSILON),
                    );
                }
            }
            let t_kill = if my_dps > 0.0 && their_hp > 0.0 {
                run + their_hp / my_dps
            } else {
                f32::INFINITY
            };
            // and the fight is with what joins it before it is won: every armed enemy we see that has us in its reach
            // within that time fires too and must be killed too (rs073: the commander fought one Brute on t_kill=6.5;
            // 30 frames later 5 were on it, t_die=0.8, and it died at 17:21)
            let (mut their_hp, mut n) = (their_hp, foes.len() as f32);
            let mut my_sum = my_dps * n;
            let mut joined: Vec<i32> = Vec::new();
            if t_kill.is_finite() {
                // - a tower too, when its reach covers where we stand or where we would fight from, within our reach of
                // the nearest attacker (rs119: the commander fought toward a Grunt at (1307,929) with BARb's LLT
                // (corllt) by it, `foes=1`, then left at t_die=1.9 with 4 on it and died at 8:13)
                let nearest = foes
                    .iter()
                    .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                    .map(|e| e.pos);
                for e in self
                    .world
                    .enemies
                    .values()
                    .filter(|e| (e.los || e.radar) && !who.contains(&e.id))
                {
                    let Some(ed) = self.def(e.def).filter(|ed| ed.is_armed() && !ed.flies) else {
                        continue;
                    };
                    let hit = self.defs.dps(ed, d) * self.fire_share(e, ed, id, o.pos, d);
                    let joins = if ed.mobile {
                        (e.pos.d2(&o.pos) - ed.range_ground).max(0.0) / ed.speed.max(f32::EPSILON)
                            <= t_kill
                    } else {
                        e.pos.d2(&o.pos) <= ed.range_ground
                            || nearest
                                .is_some_and(|p| e.pos.d2(&p) <= ed.range_ground + d.range_ground)
                    };
                    if hit > 0.0 && joins {
                        dps_in += hit;
                        their_hp += self.world.enemy_hp(g, e, ed);
                        my_sum += if self.at_ours(e, id, o.pos, d) {
                            self.defs.dps_reach(
                                d,
                                ed,
                                1.0,
                                self.defs.e_ours,
                                self.defs.e_sto_ours,
                                0.0,
                            )
                        } else {
                            land(e, ed)
                        };
                        n += 1.0;
                        joined.push(e.id);
                    }
                }
            }
            let my_dps = my_sum / n.max(1.0);
            let t_kill = if my_dps > 0.0 && their_hp > 0.0 {
                run + their_hp / my_dps
            } else {
                f32::INFINITY
            };
            let t_die = hp / dps_in;
            // but they don't all fire till the end: it kills them one at a time, and each stops firing once dead. What
            // it takes is each one's dps for as long as that one lives, the one hurting most per second of our fire
            // first; t_kill against t_die counted every attacker alive to the last (rs083: the commander left two
            // Instigators 9 times of 12 on `t_die=29.5 t_kill=39.4 foes=2`, while they lived in the base and killed a
            // Solar and 2 extractors; fought in turn it takes about 3/4 of that)
            // - and its D-gun is paid from one store for the whole fight: priced against each foe alone, every Grunt of eight
            // got the store's shots and died in 1.3-2.0 s; the commander fought at `t_die=5.1 taken=2672` against hp 2859
            // with `e_free=64`, the D-gun silent, and died 9 s later (rs243 f=8475)
            let n_all = (who.len() + joined.len()).max(1) as f32;
            let parts: Vec<(i32, f32, f32)> = who
                .iter()
                .chain(joined.iter())
                .filter_map(|a| self.world.enemies.get(a))
                .filter_map(|e| {
                    self.def(e.def).map(|ed| {
                        // closed on at a building of ours as in the first sum: read by `dps_ours` alone a Thud razing our
                        // lab outranged and outpaced the commander, `taken=inf`, and it left 25 times while the lab fell
                        // (rs217 f=13935-14850, `t_kill=37.7 taken=inf` 70-150 from Bot Lab #25101)
                        let mine = if self.at_ours(e, id, o.pos, d) {
                            self.defs.dps_reach(
                                d,
                                ed,
                                n_all,
                                self.defs.e_ours,
                                self.defs.e_sto_ours,
                                0.0,
                            )
                        } else {
                            self.defs.dps_ours_n(d, ed, n_all)
                        };
                        let ehp = self.world.enemy_hp(g, e, ed);
                        (
                            e.id,
                            // one hitting us now fires on us; one joining fires its share (`fire_share`)
                            self.defs.dps(ed, d)
                                * if who.contains(&e.id) {
                                    1.0
                                } else {
                                    self.fire_share(e, ed, id, o.pos, d)
                                },
                            if mine > 0.0 {
                                ehp / mine
                            } else {
                                f32::INFINITY
                            },
                        )
                    })
                })
                .collect();
            // each one's fire on us and our seconds to kill it, logged: one we cannot hurt reads `taken=inf`
            let line_why: String = parts
                .iter()
                .map(|(i, h, k)| format!(" #{i}:{h:.0}/{k:.1}"))
                .collect();
            let mut line: Vec<(f32, f32)> = parts.iter().map(|&(_, h, k)| (h, k)).collect();
            // one it cannot hurt (it outranges and outpaces us) fires on us while the fight lasts, until the last one it
            // can kill is dead and it walks off; read as forever, a Leveler 700 off (`#2450:106/inf`) made `taken=inf` and the
            // commander left its lab 25 times to three Thuds (rs217 f=13935-14850). With none it can kill, it cannot win
            let taken = if !line.iter().any(|x| x.1.is_finite()) {
                f32::INFINITY
            } else {
                let never: f32 = line.iter().filter(|x| !x.1.is_finite()).map(|x| x.0).sum();
                line.retain(|x| x.1.is_finite());
                line.sort_by(|a, b| (b.0 * a.1).total_cmp(&(a.0 * b.1)));
                let mut t = run;
                let mut sum: f32 = 0.0;
                for &(h, k) in &line {
                    t += k;
                    sum += h * t;
                }
                sum + never * t
            };
            let wins = taken < hp;
            let near = foes
                .iter()
                .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                .map(|e| e.pos);
            // help on the way: a unit of ours that kills the attackers before the builder dies saves it at its post, as a
            // player keeps the constructor building while the commander or a Pawn takes the scout (rs079: 147 leaves in 4
            // min, four Construction Bots fleeing a Rover (corfav) at `t_die=23.9` while the commander fought it at
            // `t_kill=13.8`)
            if !wins && their_hp > 0.0 {
                let t_help = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done && q.id != id)
                    .filter_map(|q| {
                        self.def(q.def)
                            .filter(|qd| qd.mobile && qd.is_armed())
                            .map(|qd| (q, qd))
                    })
                    .map(|(q, qd)| {
                        let dps: f32 = foes
                            .iter()
                            .filter_map(|e| self.def(e.def))
                            .map(|ed| self.defs.dps(qd, ed))
                            .sum::<f32>()
                            / foes.len().max(1) as f32;
                        let reach = near.map_or(f32::INFINITY, |p| {
                            (q.pos.d2(&p) - qd.range_ground).max(0.0) / qd.speed.max(f32::EPSILON)
                        });
                        if dps > 0.0 {
                            reach + their_hp / dps
                        } else {
                            f32::INFINITY
                        }
                    })
                    .fold(f32::INFINITY, f32::min);
                if t_help < t_die {
                    continue;
                }
            }
            // a fight it wins is fought where it stands when its reach covers theirs: what hits it is in its reach and it
            // fires while it builds, so walking at them only leaves the job, and a raider faster than it leads it on across
            // the map (rs117: the commander `fight at (2781,1300) to (1212,845)` after one Grunt, from minute 2 to 9 on
            // BARb's half at (461,698), while the Solar it rated v=10296 at home waited and energy stalled minutes 4-10).
            // It walks at them only when one outranges it and it can close on that one; one that outranges it and is
            // faster kites it, and it leaves.
            let outranging: Vec<(i32, &Def)> = foes
                .iter()
                .filter_map(|e| self.def(e.def).map(|ed| (e.id, ed)))
                .filter(|(_, ed)| ed.range_ground > d.range_ground)
                .collect();
            // - but one firing on a building of ours stands there till the building is down: it is not kiting, and the
            // commander closes on it (rs177 8:22-9:00: 44 `leave` at hp 98-100% from Thuds - 45 elmo/s against 37.5, reach
            // over its 300 - shelling the Vehicle Plant and the Bot Lab, `t_die=16.7 t_kill=12.7`; both labs lost)
            let on_ours: Vec<i32> = self
                .world
                .own
                .values()
                .filter(|b| self.def(b.def).is_some_and(|bd| !bd.mobile))
                // - one it reaches before the building is down: after, the walk saves nothing and the raider has moved on.
                // Any building's attackers at any distance read as on ours, so a Grunt coming on was walked at 1856 off
                // instead of met where the commander stood (rs215 f=10245 `fight at (2964,718) to (1108,755)
                // [corak#4469:74@1856]`, 17 s and no job while the extractor it fired on died anyway)
                .flat_map(|b| {
                    let (dps, who) = self.fire_on(g, b);
                    let hp = if b.hp > 0.0 {
                        b.hp
                    } else {
                        self.def(b.def).map_or(0.0, |bd| bd.health)
                    };
                    let close =
                        (o.pos.d2(&b.pos) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON);
                    if close <= hp / dps.max(f32::EPSILON) {
                        who
                    } else {
                        Vec::new()
                    }
                })
                // - and one with a building of ours in its reach, between shots or between targets: read off its shots
                // alone, a Gator on the lab dropped out each reload, read as `coming`, and the hold stopped the fight the
                // commander had picked the tick before (rs203 f=4605 `fight ... corgator#12390`, STOP at f=4631, the
                // commander still 17 s while it burnt the lab; again f=21414/21438). A constructor of ours is in it too: it
                // stands at its job like a building (rs204 f=4620-4736: the hold stopped the commander while a Grunt shot
                // Construction Bot #21145 and then an extractor)
                .chain(
                    self.world
                        .enemies
                        .iter()
                        .filter(|(_, e)| self.at_ours(e, id, o.pos, d))
                        .map(|(&eid, _)| eid),
                )
                .collect();
            // - nor one standing or coming on: kiting is moving off as we close, read off its heading as a player sees it
            // (rs177 f=15960-16050: Thuds standing 520-560 off and firing, `t_die=16.7 t_kill=12.7`, left 32 times)
            let going = |eid: &i32| {
                self.world.enemies.get(eid).is_some_and(|e| {
                    e.vel.x * (e.pos.x - o.pos.x) + e.vel.z * (e.pos.z - o.pos.z) > 0.0
                })
            };
            let kited = !outranging.is_empty()
                && outranging
                    .iter()
                    .all(|(eid, ed)| ed.speed >= d.speed && !on_ours.contains(eid) && going(eid));
            // - with no job too: idle, it waits where it stands for what comes into its reach rather than follow a raider
            // off (rs119: `fight at (1525,975) to (1307,929)` after one Grunt, into an LLT; dead at 8:13)
            // It holds only while what it fights is in its reach, or is a faster foe moving off (the rs117 chase): a foe
            // outside its reach shooting a building of ours is not fought from where it stands (rs179 2:43-2:57: 23 `hold`
            // at (2453,1338), `t_kill=0.7`, no shot fired, while a Grunt killed the Bot Lab frame 180 off and then an
            // extractor frame)
            let first = foes
                .iter()
                .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)));
            let in_reach = first.is_some_and(|e| e.pos.d2(&o.pos) <= d.range_ground);
            let fleeing = first.is_some_and(|e| {
                self.def(e.def).is_some_and(|ed| ed.speed >= d.speed)
                    && going(&e.id)
                    && !on_ours.contains(&e.id)
            });
            // - and one coming on: outranging nothing of ours, it must come into our reach to fire, and the commander fires
            // while it builds; walking at it gives up the job for a fight that comes to it anyway (rs186 f=3105: the
            // commander 280 off its Tidal turned back `fight at (1809,1158) to (2748,1487)` after a Rascal 996 off, the
            // Tidal never built; the Hooked winner f2b2c46a had one at that very site by 0:34). A foe standing still is
            // not coming: it fires on something else (the rs179 Grunt on the Bot Lab)
            // (rs186 decide f=3765: a Gator shooting our Solars read as coming and the commander held while it burnt them)
            let coming = first.is_some_and(|e| {
                !on_ours.contains(&e.id)
                    && e.vel.x * (o.pos.x - e.pos.x) + e.vel.z * (o.pos.z - e.pos.z) > 0.0
            });
            // - and one moving faster than it now, whatever its heading: the fight is its choice, a walk at it can't force
            // one, and the job waits for nothing (rs186 f=3046-3105: a Rascal crossing at 111 elmo/s, firing on a building
            // 996 off, drew the commander off its Tidal). One standing at a building of ours moves at nothing and is
            // walked to (the rs179 Grunt on the Bot Lab frame)
            // A raider firing on a building of ours is not that: it strafes while it fires, faster than the commander, and
            // stays till the building is down, so it is walked to like the others on ours (rs197 f=6825-7080: `hold
            // t_kill=4.7 t_die=39.5` while Incisor #3073 killed 5 Solars ~460 off; engaged later it killed 5 Incisors for
            // 73 hp. rs195 f=4200: Grunt #27508 killed the Tidal 415-720 off the holding commander)
            let outpaces = first.is_some_and(|e| {
                !on_ours.contains(&e.id)
                    && (e.vel.x * e.vel.x + e.vel.z * e.vel.z).sqrt() * FPS > d.speed
            });
            if wins
                && near.is_some()
                && outranging.is_empty()
                && (in_reach || fleeing || coming || outpaces)
            {
                // an earlier fight order would walk it on: idle, it stops where it is
                if matches!(o.job, Job::None | Job::Fight(_)) {
                    g.stop(id);
                }
                if g.frame - o.job_frame >= SLOW {
                    g.log(&format!(
                        "[ANV-SAFE] f={} {} #{} hold at ({:.0},{:.0}) hp={hp:.0} dps_in={dps_in:.0} t_die={t_die:.1} t_kill={t_kill:.1} taken={taken:.0} range={:.0} foes={} near={:.0} reach={in_reach} fleeing={fleeing} coming={coming} outpaces={outpaces} on_ours={}",
                        g.frame, d.name, id, o.pos.x, o.pos.z, d.range_ground, foes.len(),
                        first.map_or(f32::NAN, |e| e.pos.d2(&o.pos)), on_ours.len()
                    ));
                }
                continue;
            }
            // a faster foe that outranges it is not left behind either: it follows and fires the whole walk out, so leaving
            // pays only where the walk to cover costs less than the fight (rs155 6:38-8:00: the commander left one Brute
            // 105 times in a row, `t_die=33.7 t_kill=5.0 taken=405` at hp=2723, cut each time by the next job pick, built
            // nothing and fell from 2723 hp to 1711; the Brute followed it all the way). The walk is the one to home or
            // the army, whichever is nearer
            let chased = kited && {
                let cover = army
                    .iter()
                    .chain(std::iter::once(&self.home))
                    .map(|p| p.d2(&o.pos))
                    .fold(f32::INFINITY, f32::min);
                dps_in * cover / d.speed.max(f32::EPSILON) >= taken
            };
            // a fight nothing of ours needs is the commander's own choice, and it pays only if what it kills is worth the
            // share of its hp it gives, of the game it carries: `taken=1630` of 2931 for one tower 427 off in their half
            // read as won, and it walked on at 1410 hp to die to the raiders behind it (rs246 f=21060-22399)
            let chosen = on_ours.is_empty() && d.commander && ends;
            // its verdict is logged (`chose=kill/hp-share`): rs247's spectator could not tell a refusal from no fight
            let mut cover_why = String::new();
            let pays = !chosen || {
                let kill: f32 = foes
                    .iter()
                    .filter_map(|e| self.def(e.def))
                    .map(|ed| self.priced(ed, &eco))
                    .sum();
                let stake = self.at_stake(g, &eco, d);
                let give = (taken / hp.max(f32::EPSILON)).min(1.0) * stake;
                cover_why = format!(" chose={kill:.0}/{give:.0}");
                kill > give
            };
            let (what, to) = if wins && pays && near.is_some() && (!kited || chased) {
                let target = foes
                    .iter()
                    .filter(|e| {
                        self.def(e.def)
                            .is_some_and(|ed| ed.range_ground > d.range_ground)
                    })
                    .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                    .map(|e| e.pos);
                ("fight", target.or(near).unwrap_or(o.pos))
            } else {
                // away from what shoots it: the nearest of our army that stands farther from the attackers than the
                // builder does, else home (rs068: armck #21011 left 'to' the army, which was the fight, t_die=0.6)
                // - where the fire comes from: the foes weighed by their fire on it. The nearest one alone pointed the walk into
                // the others and turned it with each step (rs243 f=8550-8730: `to (1242,724)`, `(1358,751)`, `(1262,572)`,
                // `(1271,451)` with home at (2530,1374); dead at (1422,723))
                let (fx, fz, fw) = foes
                    .iter()
                    .filter_map(|e| self.def(e.def).map(|ed| (e.pos, self.defs.dps(ed, d))))
                    .fold((0.0f32, 0.0f32, 0.0f32), |(x, z, w), (p, h)| {
                        (x + p.x * h, z + p.z * h, w + h)
                    });
                let threat = if fw > 0.0 {
                    Vec3::new(fx / fw, o.pos.y, fz / fw)
                } else {
                    near.unwrap_or(o.pos)
                };
                // - and out of the reach of every armed enemy we see there, or it stands under their fire still (rs074: the
                // commander 'left' to the nearest Pawn for 108 s, inside the Aggravators' 475 reach, and died at 13:13)
                let shot = |p: &Vec3| {
                    self.world
                        .enemies
                        .values()
                        .filter(|e| e.los || e.radar)
                        .filter_map(|e| {
                            self.def(e.def)
                                .filter(|ed| ed.is_armed() && !ed.flies)
                                .map(|ed| (e, ed))
                        })
                        .any(|(e, ed)| e.pos.d2(p) <= ed.range_ground)
                };
                // home is cover too, and the nearer of the two wins (rs079: `armck #14928 leave at (1228,3196) to
                // (5978,4141)` - a Pawn 4800 out by BARb's base preferred to home 300 away)
                // home passes the same tests: when their army stands at our base, home is the fight, and a walk there
                // crosses it (rs162 15:40: the commander left the corner (2930,568) 'to' home (2530,1374) through a
                // Leveler, an Instigator and a Brute at our start, dps_in=771, and died at (2473,1370)). With no cover
                // that passes, it walks straight off the threat until out of every foe's reach, within the map
                let off = || {
                    let reach = foes
                        .iter()
                        .filter_map(|e| self.def(e.def))
                        .map(|ed| ed.range_ground)
                        .fold(0.0, f32::max);
                    let (dx, dz) = (o.pos.x - threat.x, o.pos.z - threat.z);
                    let n = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
                    let step = (reach - n).max(0.0) + d.speed * t_die.max(1.0 / 30.0);
                    let (w, h) = g.map_size();
                    Vec3::new(
                        (o.pos.x + dx / n * step).clamp(0.0, w),
                        o.pos.y,
                        (o.pos.z + dz / n * step).clamp(0.0, h),
                    )
                };
                // - and of those, the one reached under the least fire: a foe as fast as it fires all the way, and past the
                // end too when the end is no cover (only cover ends a chase); a slower one while the walk is in its reach
                // (a walk past the threat pays for it: rs076, armck #12104 sent 1950 east to a Pawn beyond the enemy),
                // read every shortest reach of theirs along it so no reach is stepped over. Taken first by distance among
                // those passing the tests above, home passed one tick and failed the next as the nearest foe changed,
                // and the walk turned between home and the open ground toward their side (rs243 f=8505-8685: `to
                // (2320,1278)`, `(1120,505)`, `(2297,1348)`, `(1528,398)`, `(1065,623)`)
                let shortest = foes
                    .iter()
                    .filter_map(|e| self.def(e.def))
                    .map(|ed| ed.range_ground)
                    .filter(|r| *r > 0.0)
                    .fold(f32::INFINITY, f32::min);
                // a place ends a chase only once what stands there kills the chasers: our fighters whose reach covers it,
                // each chaser in turn, and never past the time it takes them to kill us. Home was read as ending it
                // whatever stood there, and the commander, at (2524,1381) with home at (2530,1374) and nothing of ours
                // armed left in the base, 'left' 9 off to `(2530,1374):208` against the army's 12955 while a Leveler
                // faster than it kept firing, and died at 6:59 (rs263 f=12330-12570)
                let after = |p: &Vec3| -> f32 {
                    let mut t = 0.0f32;
                    for (e, ed) in foes
                        .iter()
                        .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                        .filter(|(_, ed)| ed.speed >= d.speed)
                    {
                        let ours: f32 = self
                            .world
                            .own
                            .values()
                            .filter(|u| u.done && u.id != o.id)
                            .filter_map(|u| {
                                self.def(u.def)
                                    .filter(|ud| ud.is_armed() && (!ud.builder || ud.commander))
                                    .filter(|ud| u.pos.d2(p) <= ud.range_ground)
                            })
                            .map(|ud| self.defs.dps(ud, ed))
                            .sum();
                        let ehp = self.world.enemy_hp(g, e, ed);
                        t += ehp / ours.max(f32::EPSILON);
                    }
                    t.min(t_die)
                };
                let walk_fire = |p: &Vec3, cover: bool| {
                    let dist = o.pos.d2(p);
                    let t_go = dist / d.speed.max(f32::EPSILON);
                    let t_after = if cover { after(p) } else { t_die };
                    let n = if shortest.is_finite() {
                        (dist / shortest).ceil().max(1.0)
                    } else {
                        1.0
                    };
                    foes.iter()
                        .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                        .map(|(e, ed)| {
                            let h = self.defs.dps(ed, d);
                            if ed.speed >= d.speed {
                                h * (t_go + t_after)
                            } else {
                                let inside = (0..=n as usize)
                                    .filter(|&i| {
                                        let k = i as f32 / n;
                                        let q = Vec3::new(
                                            o.pos.x + (p.x - o.pos.x) * k,
                                            o.pos.y,
                                            o.pos.z + (p.z - o.pos.z) * k,
                                        );
                                        e.pos.d2(&q) <= ed.range_ground
                                    })
                                    .count() as f32;
                                h * inside / (n + 1.0) * t_go
                            }
                        })
                        .sum::<f32>()
                };
                let off_at = off();
                // the commander's walk out risks the game on the way as its jobs' walks do: priced by the fire of the foes
                // it sees alone, a Pawn of ours deep in their half read as the cover, and it left `to (1173,778)`, `(905,0)`,
                // `(582,579)` with home at (2530,1374), walked into a tower's reach and died at 12:26 (rs246 f=20430-22399).
                // The fire taken is that share of its hp, so of the stake; the way's risk is `com_risk` along the path
                let com = (d.commander && ends).then(|| {
                    let (_, raider, ready) = self.spot_hold(g);
                    (self.at_stake(g, &eco, d), self.com_hold(), raider, ready)
                });
                let price = |p: &Vec3, cover: bool| {
                    let fire = walk_fire(p, cover);
                    match com {
                        Some((stake, hold, raider, ready)) => {
                            (fire / hp.max(f32::EPSILON)).min(1.0) * stake
                                + self
                                    .com_risk(
                                        g,
                                        d,
                                        o.def,
                                        o.pos,
                                        *p,
                                        0.0,
                                        stake,
                                        hold,
                                        (ready, raider),
                                    )
                                    .0
                        }
                        None => fire,
                    }
                };
                // the covers it weighed, each with its price (home marked `shot` when under their reach): a leave
                // toward their side said nothing of why (rs246 f=20430-20805)
                // - and the commander weighs home under fire too, as no cover (the fire goes on past the walk, as on the
                // walk off): left out, the walk off the raiders at our base was the only way left and it led into their
                // half (rs246 f=20430 `cover=[home:shot (1173,778):11212]`)
                let home_shot = (com.is_some() && shot(&self.home))
                    .then(|| (self.home, price(&self.home, false)));
                let mut cands: Vec<(Vec3, f32)> = army
                    .iter()
                    .chain(std::iter::once(&self.home))
                    .filter(|p| !shot(p))
                    .map(|p| (*p, price(p, true)))
                    .chain(std::iter::once((off_at, price(&off_at, false))))
                    .chain(home_shot)
                    .collect();
                cands.sort_by(|a, b| a.1.total_cmp(&b.1));
                cover_why += &format!(
                    " cover=[{}{}]",
                    if shot(&self.home) { "home:shot " } else { "" },
                    cands
                        .iter()
                        .take(4)
                        .map(|(p, c)| format!("({:.0},{:.0}):{c:.0}", p.x, p.z))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                let to = cands
                    .into_iter()
                    .min_by(|a, b| {
                        a.1.total_cmp(&b.1)
                            .then(a.0.d2(&o.pos).total_cmp(&b.0.d2(&o.pos)))
                    })
                    .map_or(off_at, |x| x.0);
                ("leave", to)
            };
            // a player cloaks the commander to walk out of a fight it can't win (owner, 2026-11-30: "also use the fucking
            // cloak"; rs144: the commander left at hp=424 with three Grunts on it, faster than it, and died 2 s later at
            // (2530,1377)). What can't be seen can't be aimed at: it pays when the share of the unit lost on the walk out,
            // at what the unit is worth (the commander: everything, when its death ends the game), exceeds the energy
            // the walk costs cloaked and moving at what energy is worth now. It hides only from foes farther than its
            // decloak distance, and only while the store pays the whole walk (an empty store drops it mid-way)
            if what == "leave" && d.can_cloak {
                let t_go = o.pos.d2(&to) / d.speed.max(f32::EPSILON);
                let need = d.cloak_cost_moving * t_go;
                let seen_by = foes.iter().any(|e| e.pos.d2(&o.pos) <= d.decloak_dist);
                let worth = if ends && d.commander {
                    everything
                } else {
                    d.value(self.defs.e_per_m)
                } * (dps_in * t_go / hp.max(f32::EPSILON)).min(1.0);
                let cost = need * eco.p_e;
                if !seen_by && eco.e_cur >= need && worth > cost {
                    hide.push(id);
                    if !o.cloaked {
                        g.cloak(id, true);
                        g.log(&format!(
                            "[ANV-CLOAK] f={} {} #{id} on at ({:.0},{:.0}) to ({:.0},{:.0}) t_go={t_go:.1} need_e={need:.0} e={:.0} worth={worth:.0} cost={cost:.0}",
                            g.frame, d.name, o.pos.x, o.pos.z, to.x, to.z, eco.e_cur
                        ));
                    }
                }
            }
            let pos = o.pos;
            // who shoots, with its dps on this builder and how far it is (it showed our dps on them: always -0 for an unarmed
            // builder, rs174 `corak#30170:-0@127` while `dps_in` was 57-373)
            let names: Vec<String> = foes
                .iter()
                .map(|e| {
                    format!(
                        "{}#{}:{:.0}@{:.0}",
                        self.def(e.def).map_or("?", |x| x.name.as_str()),
                        e.id,
                        self.def(e.def).map_or(0.0, |ed| self.defs.dps(ed, d)),
                        e.pos.d2(&pos)
                    )
                })
                .collect();
            // the order once per tick of fire: the engine keeps it until the next
            if g.frame - o.job_frame < SLOW && matches!(o.job, Job::None | Job::Fight(_)) {
                continue;
            }
            if what == "fight" {
                g.fight_to(id, to, 0);
            } else {
                g.move_to(id, to, 0);
            }
            let took: Vec<(i32, f32)> = foes.iter().map(|e| (e.id, e.pos.d2(&pos))).collect();
            // the frame it stands at, seconds left at its build power: a coming foe that gets there later is not counted
            // (threat); logged so a leave from a frame shows what it weighed (rs184 spectator: the leave could not be read)
            let fin = self
                .world
                .own
                .get(&id)
                .and_then(|o| self.frame_left(o, d))
                .map_or("-".to_string(), |f| format!("{f:.1}"));
            g.log(&format!(
                "[ANV-SAFE] f={} {} #{} {} at ({:.0},{:.0}) to ({:.0},{:.0}) hp={hp:.0} dps_in={dps_in:.0} t_die={t_die:.1} t_kill={t_kill:.1} taken={taken:.0} fin={fin} e_free={:.0} dps={my_dps:.0} foes={} [{}] line=[{line_why} ]{cover_why}",
                g.frame, d.name, id, what, pos.x, pos.z, to.x, to.z, self.defs.e_ours, foes.len(), names.join(" ")
            ));
            if what == "fight" {
                self.engaged.insert(id, took);
            } else {
                self.engaged.remove(&id);
            }
            // the extractor it walks away from is still the one it is taking (rs187 f=6000-6150: constructor 7562's claim
            // at (1096,1272) came and went with each leave from one Gator, and the army's front flipped with it)
            if let Some(Job::Build { def, pos }) = self.world.own.get(&id).map(|o| o.job.clone()) {
                if self.def(def).is_some_and(|d| d.is_mex()) {
                    self.leave_claim.insert(id, pos);
                }
            }
            if let Some(o) = self.world.own.get_mut(&id) {
                // a fight is a job: the pick leaves it be until it is over (above)
                o.job = if what == "fight" {
                    Job::Fight(to)
                } else {
                    Job::None
                };
                o.spend = 0.0;
                o.job_frame = g.frame;
            }
        }
        // a rescue that turns into a threat to the rescuer ends with its order: the engine kept the commander's ATTACK on
        // a Rover for 70 s after safety took over, as `hold` gives no order (rs176 f=4100-6185, STOP only at the end)
        for id in threatened {
            if self.rescue.remove(&id).is_some() {
                g.stop(id);
            }
        }
        for o in self.world.own.values_mut() {
            let on = hide.contains(&o.id);
            if o.cloaked && !on {
                g.cloak(o.id, false);
                g.log(&format!(
                    "[ANV-CLOAK] f={} #{} off at ({:.0},{:.0})",
                    g.frame, o.id, o.pos.x, o.pos.z
                ));
            }
            o.cloaked = on;
        }
        // old hits drop out once past the window
        let f = g.frame;
        for o in self.world.own.values_mut() {
            o.hits.retain(|h| f - h.0 <= 2 * SLOW);
        }
    }

    /// The worth in metal of `rate` energy a second over `secs` (a cost when negative). Energy short now is worth `p_e`, but
    /// a lasting draw is met by building its energy: our builder's cheapest producer per energy a second (its metal and
    /// energy cost, at what energy buys through a converter), paid once - so a draw costs the lesser of the two. Surplus
    /// energy is worth `p_e` while it covers the shortage only as long as no producer is cheaper, so it takes the same bound.
    pub fn energy_flow(&self, b: &Def, g: &Game, eco: &Eco, rate: f32, secs: f32) -> f32 {
        let at_price = rate * eco.p_e * secs;
        let make = b
            .options
            .iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| d.weapons.is_empty() && !d.factory)
            .filter_map(|d| {
                let er = energy_rate(d, g);
                (er > 0.0).then(|| d.value(self.defs.e_per_m) / er)
            })
            .fold(f32::INFINITY, f32::min);
        if rate < 0.0 {
            at_price.max(rate * make)
        } else {
            at_price.min(rate * make).max(rate * eco.e_floor * secs)
        }
    }

    /// The measured life of an extractor at `at`: the time between our losses there - from when we first began one there
    /// to now, over how many died there (the mean of an exponential life, as the constructors' life is reckoned). None
    /// while none has died there. The time since counts while the spot stands empty too, so a spot the raids leave alone
    /// reads safer again by the minute, as a player retakes it once the raiders are gone. The raid model counts one raid
    /// and the army winning the spot back for the rest of the game; the game showed the raid coming back (rs180: (1984,640)
    /// begun 3 times and lost each time, after 10 to 64 s, while it read `kept=263/369 held=0.00 won=0.92`)
    fn spot_life(&self, g: &Game, at: Vec3, d: &Def) -> Option<f32> {
        // the same spot: within the extractor's footprint of it (8 elmos a footprint square)
        let r = (d.xsize.max(d.zsize).max(1) * 8) as f32;
        let is_mex = |def: i32| self.def(def).is_some_and(|x| x.is_mex());
        let (n, first) = self
            .world
            .deaths
            .iter()
            .filter(|x| is_mex(x.0) && x.1.d2(&at) <= r)
            .fold((0usize, g.frame), |(n, f), x| (n + 1, f.min(x.4)));
        (n > 0).then(|| (seconds(g.frame - first) / n as f32).max(1.0 / FPS))
    }

    /// Under a spot's measured life `l`: the seconds of `left` an extractor stands there once up, counting that its frame
    /// must first live through the `tb` seconds of its build (rs181: capping the standing time alone left `v=505
    /// kept=247/890` at (1984,1272), a frame begun at 9:25 and killed at 9:29 - 10 of 11 frames lost, 8 unfinished), and
    /// the share of a builder standing there `tb` seconds that meets the next raid
    fn spot_odds(l: Option<f32>, tb: f32, left: f32) -> (f32, f32) {
        match l {
            None => (left, 0.0),
            Some(l) => {
                let up = (-tb / l).exp();
                (up * l * (1.0 - (-left / l).exp()), 1.0 - up)
            }
        }
    }

    /// The building of ours under fire an armed builder (the commander) goes to save, as a player sends the commander at
    /// the raider on the lab: one it gets to before the attackers kill it (their dps on it against its hp), whose
    /// attackers it beats (what they take of it, killed one at a time as `safety` reckons them), and that is worth more
    /// than its time away - there and back and the fight, at the value a second of its time makes at its job (`rate`) -
    /// and the hp it spends, at its value per hp. Worth: the building's value and the builder time a rebuild takes at that
    /// rate. Without it one Grunt killed our Bot Lab in 32 s, 790 from the commander at home, which had beaten Grunts
    /// alone at 2:43 (rs174 3:23-3:55; the army's one Pawn stood 480 off).
    /// `on`: the building it is already going to. A raider fires in bursts and the last second's hits miss it between them,
    /// so there one in sight with the building in its reach counts too (counted by hits alone, the rescue of the Bot Lab
    /// ended and began again every 3-4 s in the rs174 replay, a stop order each time).
    fn rescue_target(
        &self,
        g: &Game,
        o: &crate::world::Own,
        d: &Def,
        rate: f32,
        on: Option<(Vec3, Vec<i32>)>,
    ) -> Option<(Vec3, String, Vec<i32>)> {
        let hp = if o.hp > 0.0 { o.hp } else { d.health };
        let ev = self.defs.e_per_m;
        let mut best: Option<(f32, Vec3, String, Vec<i32>)> = None;
        // each building under fire that was not taken, and the first test it failed: the refusals were never logged,
        // and rs218's base raid (7:59-8:30, a Leveler and a Brute razing 12 buildings 150-450 from the commander) left
        // no line at all to say why the commander stayed
        let mut why: Vec<String> = Vec::new();
        // a raider left alone razes one building after another until something kills it: rs218 7:59-8:30 a Leveler and a
        // Brute took 3 Sentries, 3 radars, 2 nano turrets and 2 extractors, each refused alone as `late` (it fell before
        // the commander got there) while the next stood behind it. As in the attack's `home_lost`: their dps on our
        // buildings times our buildings' metal per hp, over the horizon, at most what stands
        let (standing_m, standing_hp) = self
            .world
            .own
            .values()
            .filter(|b| b.done)
            .filter_map(|b| self.def(b.def).filter(|bd| !bd.mobile).map(|bd| (b, bd)))
            .fold((0.0f32, 0.0f32), |a, (b, bd)| {
                (
                    a.0 + bd.value(ev),
                    a.1 + if b.hp > 0.0 { b.hp } else { bd.health },
                )
            });
        let m_per_hp = standing_m / standing_hp.max(f32::EPSILON);
        let horizon = self.horizon(g);
        // a frame too, for the share of it already built (rs179 2:54-3:00: a Grunt killed a Bot Lab frame and an
        // extractor frame while the commander stood 100-330 off; with finished buildings only, neither was a candidate)
        for b in self.world.own.values() {
            let Some(bd) = self.def(b.def).filter(|bd| !bd.mobile) else {
                continue;
            };
            let built = if b.done {
                1.0
            } else {
                b.progress.clamp(0.0, 1.0)
            };
            if built <= 0.0 {
                continue;
            }
            let (_, mut who) = self.fire_on(g, b);
            if let Some((_, had)) = on.as_ref().filter(|x| x.0.d2(&b.pos) <= f32::EPSILON) {
                // the raiders it came for stay until killed or seen gone (in sight or radar, out of their reach of it);
                // a raider shooting from the dark leaves no mark between hits (rs174 f=6180-6510: the Bot Lab's
                // Grunt out of sight, the rescue let go for 11 s), and one in sight in reach of it counts too
                let body = bd.radius;
                let reach = |e: &crate::world::Enemy| {
                    self.def(e.def).is_some_and(|ed| {
                        ed.mobile && ed.is_armed() && e.pos.d2(&b.pos) <= ed.range_ground + body
                    })
                };
                let more: Vec<i32> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| !who.contains(&e.id))
                    .filter(|e| {
                        if e.los || e.radar {
                            reach(e)
                        } else {
                            had.contains(&e.id)
                        }
                    })
                    .map(|e| e.id)
                    .collect();
                who.extend(more);
            }
            let foes: Vec<(&crate::world::Enemy, &Def)> = who
                .iter()
                .filter_map(|a| self.world.enemies.get(a))
                .filter_map(|e| {
                    self.def(e.def)
                        .filter(|ed| ed.mobile && ed.is_armed())
                        .map(|ed| (e, ed))
                })
                .collect();
            if foes.is_empty() {
                continue;
            }
            let on_b: f32 = foes.iter().map(|(_, ed)| self.defs.dps(ed, bd)).sum();
            let b_hp = if b.hp > 0.0 { b.hp } else { bd.health };
            let t_b = b_hp / on_b.max(f32::EPSILON);
            let t_go = (o.pos.d2(&b.pos) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON);
            // the building itself is saved only if reached before it falls; the raid goes on either way
            let saved = t_go < t_b;
            // killed one at a time, the one hurting it most per second of our fire first (as in safety)
            let fight_line = |e: &crate::world::Enemy, ed: &Def| {
                // it stands at what it fires on, so it is closed on at any speed and every weapon counts (rs218
                // f=15375: a Brute at the Bot Lab read `unhurtable`, faster than the commander and out of its
                // laser's range as if it chose the distance)
                let mine =
                    self.defs
                        .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0);
                let ehp = self.world.enemy_hp(g, e, ed);
                (
                    self.defs.dps(ed, d),
                    if mine > 0.0 {
                        ehp / mine
                    } else {
                        f32::INFINITY
                    },
                    e.id,
                )
            };
            // (dps on the commander, our time to kill it, id, seconds into the fight it starts firing)
            let mut line: Vec<(f32, f32, i32, f32)> = foes
                .iter()
                .map(|(e, ed)| {
                    let (h, k, id) = fight_line(e, ed);
                    (h, k, id, 0.0)
                })
                .collect();
            // and what comes to the fight joins it: every armed enemy in sight or radar that reaches the building before
            // the fight is over fires from the second it gets there, and is killed in its turn. Weighed against the raiders
            // at the building alone, the commander went to save a Tidal in the middle `worth=230 cost=34` at 23:14 and died
            // there at 24:25 to seven Levelers and a Pounder that came on it, 200-500 off (rs245 f=41820-43950)
            let mut joined = 0usize;
            loop {
                let t_end = t_go + line.iter().map(|x| x.1).sum::<f32>();
                let comers: Vec<(f32, f32, i32, f32)> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| (e.los || e.radar) && !line.iter().any(|x| x.2 == e.id))
                    .filter_map(|e| {
                        let ed = self
                            .def(e.def)
                            .filter(|ed| ed.mobile && ed.is_armed() && ed.speed > 0.0)?;
                        let at = (e.pos.d2(&b.pos) - ed.range_ground).max(0.0) / ed.speed;
                        (at < t_end).then(|| {
                            let (h, k, id) = fight_line(e, ed);
                            (h, k, id, (at - t_go).max(0.0))
                        })
                    })
                    .collect();
                if comers.is_empty() {
                    break;
                }
                joined += comers.len();
                line.extend(comers);
                if line.iter().any(|x| !x.1.is_finite()) {
                    break;
                }
            }
            if line.iter().any(|x| !x.1.is_finite()) {
                let names: Vec<String> = foes
                    .iter()
                    .filter(|(_, ed)| self.defs.dps_ours(d, ed) <= 0.0)
                    .map(|(e, ed)| format!("{}#{}", ed.name, e.id))
                    .collect();
                why.push(format!(
                    "{}#{} unhurtable {}",
                    bd.name,
                    b.id,
                    names.join(",")
                ));
                continue;
            }
            line.sort_by(|a, b| (b.0 * a.1).total_cmp(&(a.0 * b.1)));
            let (mut t, mut taken) = (0.0f32, 0.0f32);
            for &(h, k, _, from) in &line {
                t = t.max(from) + k;
                taken += h * (t - from).max(0.0);
            }
            if taken >= hp {
                why.push(format!(
                    "{}#{} dies taken={taken:.0}/{hp:.0} joined={joined}",
                    bd.name, b.id
                ));
                continue;
            }
            let spent = taken / d.health.max(f32::EPSILON) * d.value(ev);
            let rebuild = bd.build_time / d.build_speed.max(f32::EPSILON);
            let here = if saved {
                (bd.value(ev) + rate * rebuild) * built
            } else {
                0.0
            };
            // only a raider that cannot open our reach over the walk and the fight is ours to kill, and only then does
            // its raid end: a faster one sees us coming and leaves to raid elsewhere (rs218 f=10380: a 29 s walk to an
            // Incisor, 85 against the commander's 37.5, at an outer extractor; rs176 the Rover at 146)
            let stays = |ed: &Def| (ed.speed - d.speed).max(0.0) * (t_go + t) <= d.range_ground;
            let on_all: f32 = foes
                .iter()
                .filter(|(_, ed)| stays(ed))
                .map(|(_, ed)| self.dps_vs(ed, &[(b.def, 1.0)]))
                .sum();
            // what stands besides the building already counted as saved
            let rest = standing_m - if saved { bd.value(ev) * built } else { 0.0 };
            // the raid runs until something of ours kills it: the first of our other armed units to get there and kill
            // what stays (its walk plus its kill time), else the horizon. Counted to the horizon alone, every raider at
            // any building was worth thousands and the commander walked 31.7 s for two Thuds while our army was 7x
            // theirs (rs216 f=23925, replayed)
            let by_other = self
                .world
                .own
                .values()
                .filter(|u| u.done && u.id != o.id)
                .filter_map(|u| {
                    self.def(u.def)
                        .filter(|ud| ud.mobile && !ud.builder && ud.is_armed())
                        .map(|ud| (u, ud))
                })
                .filter_map(|(u, ud)| {
                    let go =
                        (u.pos.d2(&b.pos) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON);
                    // only a unit already answering: in reach of the building, or hunting one of them. rs218 f=14820: a
                    // Warrior of the army's `defend kept (2530,1374)` read as the answer in 7.1 s, 538 from the Leveler
                    // and closing to 451, while the Leveler razed the Sentries and lived to 11:26
                    let coming = go <= 0.0
                        || self
                            .army
                            .hunt
                            .get(&u.id)
                            .is_some_and(|h| foes.iter().any(|(e, _)| e.id == *h));
                    if !coming {
                        return None;
                    }
                    let k: f32 = foes
                        .iter()
                        .filter(|(_, ed)| stays(ed))
                        .map(|(e, ed)| {
                            let ehp = self.world.enemy_hp(g, e, ed);
                            ehp / self
                                .defs
                                .dps_reach(ud, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0)
                                .max(f32::EPSILON)
                        })
                        .sum();
                    // and only one that outlives them: rs218 f=14820 three units defended 250 from the Sentries and
                    // the Leveler, a riot tank of 1400 hp, lived to 11:26
                    let on_u: f32 = foes
                        .iter()
                        .filter(|(_, ed)| stays(ed))
                        .map(|(_, ed)| self.defs.dps(ed, ud))
                        .sum();
                    let u_hp = if u.hp > 0.0 { u.hp } else { ud.health };
                    (k < u_hp / on_u.max(f32::EPSILON)).then_some((
                        go + k,
                        u.id,
                        ud.name.as_str(),
                        u.pos,
                    ))
                })
                .fold(
                    (horizon, 0, "-", o.pos),
                    |a, x| if x.0 < a.0 { x } else { a },
                );
            let (by_other, by_id, by_name, by_at) = by_other;
            let by_d = foes
                .iter()
                .map(|(e, _)| e.pos.d2(&by_at))
                .fold(f32::INFINITY, f32::min);
            let raid = (on_all * m_per_hp * (by_other - t_go - t).max(0.0)).min(rest.max(0.0));
            // ours to kill only if we are there first (rs216 f=23925: a 31.7 s walk for two Thuds the army met at 23.9)
            let first = t_go + t <= by_other;
            let kill: f32 = if first {
                foes.iter()
                    .filter(|(_, ed)| stays(ed))
                    .map(|(_, ed)| ed.value(ev))
                    .sum()
            } else {
                0.0
            };
            let worth = here + raid + kill;
            let cost = rate * (2.0 * t_go + t) + spent;
            let net = worth - cost;
            if net <= 0.0 {
                why.push(format!(
                    "{}#{} worth={worth:.0} raid={raid:.0} by_other={by_other:.1}:{by_name}#{by_id}@{by_d:.0} kill={kill:.0} cost={cost:.0} joined={joined} t_go={t_go:.1} t_fight={t:.1}",
                    bd.name, b.id
                ));
            }
            if net > 0.0 && best.as_ref().is_none_or(|x| net > x.0) {
                let note = format!(
                    "[save={}@{:.0},{:.0} worth={worth:.0} here={here:.0} raid={raid:.0} by_other={by_other:.1}:{by_name}#{by_id}@{by_d:.0} kill={kill:.0} cost={cost:.0} joined={joined} t_go={t_go:.1} t_b={t_b:.1} t_fight={t:.1} taken={taken:.0}/{hp:.0} foes={}]",
                    bd.name,
                    b.pos.x,
                    b.pos.z,
                    foes.iter().map(|(e, ed)| format!("{}#{}", ed.name, e.id)).collect::<Vec<_>>().join(",")
                );
                // in the order it kills them: the first is the one it attacks
                best = Some((net, b.pos, note, line.iter().map(|x| x.2).collect()));
            }
        }
        if best.is_none() && !why.is_empty() {
            g.log(&format!(
                "[ANV-RESCUE] f={} {} #{} at ({:.0},{:.0}) none: {}",
                g.frame,
                d.name,
                o.id,
                o.pos.x,
                o.pos.z,
                why.join("; ")
            ));
        }
        best.map(|(_, p, n, f)| (p, n, f))
    }

    /// A build order given and not yet arrived at the unit (see on_frame), and not found lost.
    pub fn in_flight(&self, u: i32) -> bool {
        self.order_watch.iter().any(|w| w.0 == u && !w.4)
    }

    pub fn builders(&mut self, g: &mut Game) {
        // a walk that does not get there: a builder that came no closer to its site than its best for as long as walking
        // the rest from there takes (and its order to arrive) is blocked - a player sees a unit that should have arrived
        // pushing at the same spot. Its job goes, and the site is out of reach for its move type (rs189: the commander's
        // Beamer order at (2176,1488) from 6:23 to 12:20, the commander pressing north at (2205,1728), z unchanged for
        // ten minutes, a cliff of 100 between it and the site; nothing built from 5:01 to 12:27)
        let walkers: Vec<(i32, Vec3, f32, f32, f32, i32, i32)> = self
            .world
            .own
            .values()
            .filter_map(|o| match o.job {
                // reached from the footprint's edge: a builder at work stands up to half the building off its centre
                Job::Build { def, pos } => self
                    .def(o.def)
                    .filter(|d| d.mobile && d.speed > 0.0 && !d.flies)
                    .map(|d| {
                        let foot = self
                            .def(def)
                            .map_or(0.0, |b| (b.xsize.max(b.zsize) * 8) as f32);
                        // the way left along the path: a detour walks off from the site in a straight line (rs189
                        // f=18150-19350: a Construction Bot 317 -> 681 straight off on its way round)
                        let _t = TimeOnDrop::new(self, "walkers");
                        let left = self
                            .path_len(g, d.path_type, o.pos, pos, d.build_distance)
                            .unwrap_or(o.pos.d2(&pos));
                        (
                            o.id,
                            pos,
                            left,
                            d.build_distance + foot / 2.0,
                            d.speed,
                            d.path_type,
                            o.hit,
                        )
                    }),
                _ => None,
            })
            .collect();
        let mut stuck: Vec<(i32, i32, Vec3, f32, f32)> = Vec::new();
        for (id, pos, dist, reach, speed, pt, hit) in walkers {
            let e = self.walk_best.entry(id).or_insert((pos, dist, g.frame));
            // one fighting or hit since is held by the fight or the safety check, not by the ground
            if e.0.d2(&pos) > 0.0 || dist < e.1 || hit > e.2 || self.engaged.contains_key(&id) {
                *e = (pos, dist, g.frame);
                continue;
            }
            // the path is measured to the reach already; the reach to the footprint only tells one that arrived
            let rest = if e.1 <= reach { 0.0 } else { e.1 };
            // and still walking: one at work, or waiting on its order, stands (rs189 f=2100-2190: the commander built a
            // Solar from 185 off its centre, the reach counted to the footprint's corner, at speed 0)
            let v = g.unit_vel(id);
            let walking = v.x.hypot(v.z) > 0.0;
            if walking
                && rest > 0.0
                && g.frame - e.2 > (rest / speed * FPS) as i32 + self.order_delay
            {
                stuck.push((id, pt, pos, e.1, (g.frame - e.2) as f32 / FPS));
            }
        }
        for (u, pt, pos, best, secs) in stuck {
            g.log(&format!("[ANV-STUCK] f={} #{u} site ({:.0},{:.0}) best={best:.0} for {secs:.0} s: out of reach", g.frame, pos.x, pos.z));
            self.no_reach.push((pt, pos));
            self.walk_best.remove(&u);
            self.claims.retain(|c| c.2 != u);
            g.stop(u);
            if let Some(o) = self.world.own.get_mut(&u) {
                o.job = Job::None;
                o.spend = 0.0;
            }
        }
        let army: Vec<Vec3> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| o.pos)
            .collect();
        let idle: Vec<i32> = self
            .world
            .own
            .values()
            // a helper (a guard never ends, so the engine never calls it idle) weighs the jobs again each slow update
            // (rs040: 7 picks between 1:40 and 5:00, the commander guarding the lab while extractors stood at 4)
            // a build order the engine dropped without starting it (no site, blocked) leaves no order and no idle call:
            // the builder is free once a slow update has passed with nothing queued (rs042: the commander stood from
            // 1:36 to the end after a wind order that never started)
            .filter(|o| {
                o.done
                    && (o.job == Job::None
                        || matches!(o.job, Job::Assist(_)) && g.frame - o.job_frame >= SLOW
                        // a reclaim order is held once the slowest order yet could have arrived (`order_delay`, measured)
                        || matches!(o.job, Job::Reclaim(_))
                            && g.unit_order_count(o.id) == 0
                            && g.frame - o.job_frame > self.order_delay
                        || matches!(o.job, Job::Build { .. })
                            && g.unit_order_count(o.id) == 0
                            && !self.in_flight(o.id))
            })
            .filter(|o| {
                self.def(o.def)
                    .is_some_and(|d| d.builder && !d.factory && d.mobile)
            })
            .filter(|o| !self.army.has(o.id))
            // one under fire, or with a raider coming at it, is the safety check's: it fights back or leaves, and picks
            // again once the threat passes. Under fire alone, one that left a raider still on its way was idle at once
            // and sent back out by the next pick, 15 frames later (rs173: 31 leaves from blip #18578, `mex=0` to 9:00)
            .filter(|o| self.threat(g, o, &army).0 <= 0.0)
            // nor one in a fight it took on: the engine calls it idle when its fight order reaches the spot, which clears
            // the job, and the pick sent it off with the foe still there (rs183 f=5190: `fight` on a Gator at 387 at
            // f=5175, `energy:armtide@1560,1032` picked 15 frames later, and the Gator killed three Solars behind it)
            .filter(|o| !self.engaged.contains_key(&o.id))
            .map(|o| o.id)
            .collect();
        // the builders with nothing to do first, then the helpers, the longest unweighed first. A helper is building
        // already: weighing it again only asks whether a better job came up, so one helper is weighed a tick, the one
        // longest unweighed (a weighed helper's job_frame is reset, so they take turns). Weighed every slow update, 40
        // helpers took 170 s of compute per game minute and the game ran at a third of its speed (rs228 f=48600,
        // `options=151485/1196`). Bounded by the tick's wall time instead (1/30 s), a faster machine or a cheaper
        // valuation weighed other helpers and took other decisions on the same game (rs264 decide: posts' `held=`
        // changed from f=10950 when the force values became cheaper; owner, 2026-12-02: "i think the catch up actually
        // ruins your entire decision tree")
        // and one whose last weighing found nothing it could take or help is in the helper's place: weighing it again only
        // asks whether something came up since. It kept its old job frame, so it stayed the longest unweighed and was
        // weighed at every slow update, first (rs266 37:00 replayed: two builders with no job, 655 frames since their
        // last, at the head of all 120 queues of the minute; every pick logged that minute was a lab worth less than
        // nothing)
        self.found_nothing.retain(|id, _| idle.contains(id));
        let waits = |o: &crate::world::Own| {
            matches!(o.job, Job::Assist(_))
                || o.job == Job::None && self.found_nothing.contains_key(&o.id)
        };
        let weighed = |o: &crate::world::Own| {
            self.found_nothing
                .get(&o.id)
                .copied()
                .unwrap_or(o.job_frame)
        };
        let mut idle = idle;
        idle.sort_by_key(|id| {
            self.world
                .own
                .get(id)
                .map_or((false, 0), |o| (waits(o), weighed(o)))
        });
        // one builder is weighed a frame, in that order, over the frames to the next slow update (`pick_next`): weighed
        // all on the slow update's frame, the job search of ~7 idle builders at ~40 ms each made that one frame 300 ms
        // and every slow frame went over the 33 ms a frame has (rs266 replayed, team 1 at 30:00: `over=120` of 120,
        // worst 311 ms of builders) - the game froze to 1 fps on the owner's machine (2026-12-02). By frame number,
        // never by the clock: the same game takes the same decisions on any machine. A helper is building already, so
        // only the one longest unweighed is queued
        let mut queue = std::collections::VecDeque::new();
        let mut helper_queued = false;
        for bid in idle {
            let Some(o) = self.world.own.get(&bid) else {
                continue;
            };
            if waits(o) {
                if helper_queued {
                    continue;
                }
                helper_queued = true;
            }
            queue.push_back((bid, o.job_frame));
        }
        // a pick cut short in the last update goes on first (`pick_next`): its plans played so far are kept
        // One whose builder took another job since (an order, a fight) or is gone is over: kept, it stood at the head in
        // the builder's place, passed over as stale on every frame, and the builder was never weighed again (vfy275: the
        // commander idle from 0:12 to the end)
        if let Some(c) = self.pick_cut {
            if self.world.own.get(&c.0).is_some_and(|o| o.job_frame == c.1) {
                queue.retain(|q| q.0 != c.0);
                queue.push_front(c);
            } else {
                self.drop_cut(g);
            }
        }
        // the picks start on the next frame: the slow pass's frame holds the world read and every part's update, and a
        // pick on it had no ceiling it could share (`frame_left`)
        self.pick_queue = queue;
        // a claim the builder no longer works on is released
        let own = &self.world.own;
        self.claims.retain(|c| {
            own.get(&c.2)
                .is_some_and(|o| matches!(o.job, Job::Build { def, .. } if def == c.0))
        });
    }

    /// A cut pick that will not go on: its kept finds are let go, as when a pick ends
    fn drop_cut(&mut self, g: &Game) {
        if let Some((u, _)) = self.pick_cut {
            g.log(&format!("[ANV-CUTS] f={} u={u} dropped after {} attempts over {} frames: the builder moved on", g.frame, self.pick_tries.get(), g.frame - self.pick_frame.get()));
        }
        self.pick_cut = None;
        self.pick_jobs = None;
        self.plan_seen.borrow_mut().1.clear();
        self.tower_seen.borrow_mut().clear();
    }

    /// The next queued idle builder weighs its jobs and takes the best (`builders` queues them at the slow update). One
    /// given a job since it was queued, or gone, or taken into the army or a fight, is passed over
    pub fn pick_next(&mut self, g: &mut Game) {
        while let Some((bid, queued)) = self.pick_queue.pop_front() {
            let ok = g.unit_def(bid) >= 0
                && g.unit_team(bid) == g.team
                && !self.army.has(bid)
                && !self.engaged.contains_key(&bid)
                && self
                    .world
                    .own
                    .get(&bid)
                    .is_some_and(|o| o.job_frame == queued);
            if !ok {
                if self.pick_cut == Some((bid, queued)) {
                    self.drop_cut(g);
                }
                continue;
            }
            // where it stands now: the world was read at the slow update, up to 14 frames ago. A pick cut short goes on
            // from where it stood when it began, as from that frame's clock (`pick_clock`): moved each frame, every path
            // and travel it had found was looked for again, and a moving builder's pick never ended (rs266 replayed:
            // no pick in 8 minutes the live game picked in)
            let (pos, hp) = if self.pick_cut == Some((bid, queued)) {
                self.pick_at
            } else {
                (g.unit_pos(bid), g.unit_health(bid))
            };
            self.pick_at = (pos, hp);
            if let Some(o) = self.world.own.get_mut(&bid) {
                if o.pos != pos || o.hp != hp {
                    o.pos = pos;
                    o.hp = hp;
                    self.world.own_gen += 1;
                }
            }
            // the look a pick takes is spread over the update's frames: each frame fills at most its share of the cache
            // misses the last update filled (counted, never timed, so the same game picks the same on any machine), and
            // a pick cut short goes again next frame, its finds kept for the update. All at once, the first pick of each
            // update did the whole update's looking in one frame and the 14 after it nothing (rs266 replayed to 40:00:
            // `options` 45 ms on one frame; owner, 2026-12-02: "barb clicks a hundread times a seconds and still doesnt
            // freeze"). Each kind of look has its own share: a plan played in the economy costs as much as hundreds
            // of cache misses, and counted as one, the misses before it grew the share past every plan (rs266
            // replayed: 386 plans on one frame). Once this update has filled more of a kind than the whole last one
            // (the first update has none before it), the last says nothing of what is left: each frame then fills as
            // many as the update's frames before it together, which leaves one frame about half of it at most. A pick
            // not done when its update ends goes on into the next, which spreads it by what this one filled
            let left = (SLOW - 1 - g.frame.rem_euclid(SLOW)) as i64;
            self.may_miss_period();
            for k in 0..KINDS {
                let (now, last) = (self.miss_now[k].get(), self.miss_last[k].get());
                // past the whole last update's count, the last says nothing of what is left: the frame's ceiling
                // alone bounds it (`frame_left`)
                // a kind the last update took none of says nothing either: its share read 0, and a walk of a kind never
                // taken was cut every frame, so never taken (vfy274)
                let share = if now >= last { i64::MAX } else { (last + left) / (left + 1) };
                self.miss_left[k].set(share.max(1));
            }
            self.miss_over.set(false);
            let retry = self.pick_cut == Some((bid, queued));
            if !retry {
                self.pick_period.set(self.period());
                self.pick_frame.set(g.frame);
                self.pick_tries.set(0);
                self.tower_seen.borrow_mut().clear();
            }
            self.pick_floor.set(if retry { self.pick_redone.get() + self.pick_cut_ms.get() } else { 0.0 });
            self.pick_spent.set(0.0);
            self.pick_redone.set(0.0);
            let ever0: [i64; KINDS] = std::array::from_fn(|k| self.looks_ever[k].get());
            let jobs0 = self.frame_tape.then(|| self.job_ms.borrow().iter().map(|(k, v)| (*k, v.1)).collect::<Vec<_>>());
            self.weigh_builder(g, bid);
            self.pick_tries.set(self.pick_tries.get() + 1);
            if let Some(j0) = jobs0 {
                // the frame tape: each attempt of a pick, what it took and where (`ANV_FRAMES`, perf_check --cost)
                let j0: std::collections::BTreeMap<&str, u64> = j0.into_iter().map(|(k, n)| (k, n as u64)).collect();
                let mut moved: Vec<(u64, &str)> = self
                    .job_ms
                    .borrow()
                    .iter()
                    .filter(|(k, _)| k.contains("miss") || **k == "path" || k.starts_with("plans.eval") || **k == "lab.cv")
                    .map(|(k, v)| ((v.1 as u64).saturating_sub(j0.get(k).copied().unwrap_or(0)), *k))
                    .filter(|x| x.0 > 0)
                    .collect();
                moved.sort_unstable_by(|a, b| b.cmp(a));
                eprintln!(
                    "[ANV-ATTEMPT] f={} bid={bid} retry={} cut={} spent={:.1} floor={:.1} looks={:?} kept=p{}:held{}/{}:facts{}/{}:raid{}/{} {}",
                    g.frame,
                    self.pick_cut == Some((bid, queued)),
                    self.miss_over.get(),
                    self.pick_spent.get(),
                    self.pick_floor.get(),
                    std::array::from_fn::<i64, KINDS, _>(|k| self.looks_ever[k].get() - ever0[k]),
                    self.memo_period(),
                    self.held_cache.borrow().0,
                    self.held_cache.borrow().1.len(),
                    self.mex_facts.borrow().0,
                    self.mex_facts.borrow().1.len(),
                    self.raid_first_cache.borrow().0,
                    self.raid_first_cache.borrow().1.len(),
                    moved.iter().take(6).map(|(n, k)| format!("{k}={n}")).collect::<Vec<_>>().join(" ")
                );
            }
            for k in 0..KINDS {
                self.miss_left[k].set(i64::MAX);
            }
            if self.miss_over.replace(false) {
                self.pick_queue.push_front((bid, queued));
                self.pick_cut = Some((bid, queued));
                self.ctr_cut += 1;
            } else {
                // a pick spread over frames says how many and how long (a pick that never ends shows as none here, and
                // as the builder idle in `[ANV-CHECK]`)
                if self.pick_tries.get() > 1 {
                    g.log(&format!("[ANV-CUTS] f={} u={bid} ended after {} attempts over {} frames", g.frame, self.pick_tries.get(), g.frame - self.pick_frame.get()));
                }
                self.pick_cut = None;
                self.pick_jobs = None;
                self.plan_seen.borrow_mut().1.clear();
                self.tower_seen.borrow_mut().clear();
            }
            return;
        }
    }

    fn weigh_builder(&mut self, g: &mut Game, bid: i32) {
        // weighed now: found nothing again only if `help` finds nothing either
        self.found_nothing.remove(&bid);
        // a dropped build order is no job: its spend must not price the builder's next pick (rs043: an order given
        // as a building finished was dropped by the engine every time, and its 8.4 metal/s still counted raised pM
        // from 1.00 to 7.48 at the re-pick 15 frames later, which turned every Solar and lab pick into an extractor)
        // and its claim goes with it: kept, the spot was hidden from the very builder that dropped it, which then
        // took the next spot over and over (rs079: the commander's extractor orders at (1176,3336), (1256,3704),
        // (1992,3288) gone 15 frames after each, one more spot each time; one extractor until 2:12)
        let mut dropped = None;
        let in_flight = self.in_flight(bid);
        if let Some(o) = self.world.own.get_mut(&bid) {
            if let Job::Build { def, pos } = o.job {
                if g.unit_order_count(bid) == 0 && !in_flight {
                    dropped = Some((def, pos, g.frame - o.job_frame, o.pos));
                    o.job = Job::None;
                    o.spend = 0.0;
                }
            }
        }
        if let Some((def, pos, age, at)) = dropped {
            self.claims.retain(|c| c.2 != bid);
            // the job the plan rested on failed: the plan goes with it
            self.drop_plan(g, bid, "its order was dropped");
            // was it built? a building of ours of that def standing there now means the order ended in it
            let built = self.world.own.values().any(|q| {
                q.def == def
                    && q.pos.d2(&pos)
                        < self
                            .def(def)
                            .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32)
            });
            if !built {
                g.log(&format!(
                    "[ANV-DROP] f={} u={bid} {} at ({:.0},{:.0}) after {age} frames, builder at ({:.0},{:.0}) can_build={}",
                    g.frame,
                    self.def(def).map_or("?", |d| d.name.as_str()),
                    pos.x,
                    pos.z,
                    at.x,
                    at.z,
                    g.can_build_at(def, pos, 0)
                ));
            }
        }
        // a builder with orders but no job of ours is helping (a guard never ends): it takes a job as soon as one
        // pays, and keeps helping otherwise
        let helping = self
            .world
            .own
            .get(&bid)
            .is_some_and(|o| matches!(o.job, Job::Assist(_)))
            || g.unit_order_count(bid) > 0;
        // the kept plan first, while nothing it rests on changed; a pick cut short is a full pick under way
        if self.pick_jobs.as_ref().is_none_or(|p| p.0 != bid) && self.follow_plan(g, bid) {
            return;
        }
        self.plans.remove(&bid);
        // a pick cut short goes on with the jobs it drew (`pick_jobs`): drawn again, their sites moved and none of the
        // plans it had played was met again (rs266 replayed: the first search done only at f=59, 364 plans on that frame)
        let (eco, mut jobs) = match self.pick_jobs.take().filter(|p| p.0 == bid) {
            Some((_, eco, jobs)) => (eco, jobs),
            None => {
                // timed as parts: untimed, a 55 ms frame showed ~20 ms in its named jobs and nothing for the rest (vfy280
                // replayed, f=69)
                let t = TimeOnDrop::new(self, "eco");
                let eco = self.eco(g);
                drop(t);
                let t = TimeOnDrop::new(self, "jobs");
                let jobs = self.jobs(g, &eco, bid);
                drop(t);
                if self.miss_over.get() {
                    return;
                }
                (eco, jobs)
            }
        };
        self.pick_jobs = Some((bid, eco.clone(), jobs.clone()));
        jobs.retain(|j| {
            !self
                .refused
                .iter()
                .any(|r| r.0 == bid && r.1 == j.def && r.2.d2(&j.pos) < f32::EPSILON)
        });
        jobs.sort_by(|a, b| {
            (b.value / b.busy.max(f32::EPSILON)).total_cmp(&(a.value / a.busy.max(f32::EPSILON)))
        });
        // the ratio rule (value per second of the builder's time) orders jobs that all start where the builder stands;
        // a job far off also leaves it there, and the next job waits the walk back. Of two jobs, A goes first when the
        // other waits less value that way: vB x (A's time + walk A->B - B's own walk) against vA x (B's time + walk B->A
        // - A's own walk) (rs133: the commander walked 46 s to the corner extractor `v=10972` before the middle one 18 s
        // off `v=4327`, a near tie by ratio; the lab went up at the corner, the middle extractor at 2:55, the first Tidal
        // at 2:39. The winner from the same start, 1415ee6a team 0: middle extractor 0:14, Tidal 0:46, lab 0:54 by the
        // pond, the corner extractor by a Construction Bot at 2:31)
        let mut new_plan = None;
        if let Some((bd, cur)) = self
            .world
            .own
            .get(&bid)
            .and_then(|o| self.def(o.def).map(|d| (d, o.pos)))
        {
            // every job against every other: a running contest against the leader alone is not an order - the corner
            // extractor (57 s off) beat the Tidal, the Radar beside the builder beat the corner extractor, and the Radar
            // `v=157` went up first at 0:23 under the Tidal `v=4606` and the lab `v=3977`; the lab was done at 1:20
            // (rs139 f=645; the winner's at 0:54, 1415ee6a team 0). The order is the one that leaves the least value
            // waiting: each step - the walk to a job and its build - holds back every job not yet done, so the whole
            // order is costed exactly by the jobs done so far and the last one (a subset search); the first job of the
            // best order goes first. Pairwise advantages summed are not that order: they put the corner extractor first
            // again (rs141 f=0: `mex@2976,32 v=10972 t=46` over the middle one `v=4327 t=18`; the lab went up at the
            // corner at 1:08, 0 factories at 1:00 as in rs133)
            // after one job the other goes up where the builder then stands if the ground there takes it (the engine's
            // placement): a Solar or a lab is placed anywhere, a Tidal only in water (rs137: the Solar at the start
            // `first` at f=0, its wait read as the walk back from the middle extractor; the extractor went up at 1:56,
            // the winner's at 0:14 - 1415ee6a team 0); an extractor's worth is its spot: the engine places one
            // anywhere, it extracts only there (rs138: the extractor moved beside the Solar read as no walk, and the
            // Solar went first again at 0:07)
            let next = |x: &Pick, from: Vec3| {
                self.def(x.def)
                    .filter(|xd| !xd.is_mex())
                    .and_then(|_| self.site(g, x.def, from, bd.build_distance))
                    .map_or(x.pos, |p| {
                        if p.d2(&from) < x.pos.d2(&from) {
                            p
                        } else {
                            x.pos
                        }
                    })
            };
            // one site holds one building (engine fact): of the jobs placed on the same ground only the one worth most
            // is in the order. Taken all, every order put up three labs on one site and two energy buildings on one
            // spot, and the labs' draw buried what energy first does (rs148 f=0: `lab@2384,1408` x3, `energy@2536,1368`
            // x2; the plans within 3% of each other)
            let mut live: Vec<usize> = Vec::new();
            for i in (0..jobs.len()).take_while(|&i| jobs[i].value > 0.0) {
                let foot = |x: &Pick| {
                    self.def(x.def)
                        .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32)
                };
                if !live.iter().any(|&k| {
                    jobs[k].pos.d2(&jobs[i].pos) < (foot(&jobs[k]) + foot(&jobs[i])) / 2.0
                }) {
                    live.push(i);
                }
            }
            // every live job is ordered, with no cut by time: a search cut to what fits the machine's time made the same
            // game choose differently on a loaded machine, and a client catching up chose worse (owner, 2026-12-02: "i
            // think the catch up actually ruins your entire decision tree"). The exact search over every order (2^n x
            // n^2) froze the game at 1 fps from the start and panicked at 5:43 once n passed the bit set's width
            // (owner's game, Comet Catcher Remake: `index out of bounds: the len is 16 but the index is 16`); the
            // order below is polynomial and takes every job
            let bd_own = bd.clone();
            let _order_t = TimeOnDrop::new(self, "order");
            let own: Vec<f32> = live
                .iter()
                .map(|&i| self.travel_secs(g, bd, cur, jobs[i].pos))
                .collect();
            let n = live.len();
            // the walk from one job to the next, the next placed where the builder then stands when the ground takes it
            let mut walk = vec![vec![0.0f32; n]; n];
            // where a building of a kind goes up from where the builder stands depends on the kind and the stand, not
            // on which job of that kind it is: found once per kind and stand, not once per pair. Asked per pair, each
            // ask laid out every lab's door lane again from all we own, n^2 x our units a pick (vfy280 replayed,
            // 0:00-1:00: 128 orders of ~130 jobs, `order=598` ms)
            let mut placed: Vec<(i32, Option<Vec3>)> = Vec::new();
            // where each job goes up after each other: the plan keeps the site its order walks to
            let mut to_at = vec![vec![Vec3::default(); n]; n];
            for k in 0..n {
                placed.clear();
                let from = jobs[live[k]].pos;
                for m in (0..n).filter(|&m| m != k) {
                    let b = &jobs[live[m]];
                    let to = if self.def(b.def).is_some_and(|d| !d.is_mex()) {
                        let p = match placed.iter().find(|e| e.0 == b.def) {
                            Some(e) => e.1,
                            None => {
                                let p = self.site(g, b.def, from, bd.build_distance);
                                placed.push((b.def, p));
                                p
                            }
                        };
                        p.filter(|p| p.d2(&from) < b.pos.d2(&from)).unwrap_or(b.pos)
                    } else {
                        b.pos
                    };
                    debug_assert_eq!(to, next(b, from));
                    to_at[k][m] = to;
                    walk[k][m] = self.travel_line_secs(bd, from, to);
                }
                // the pick ran out of its share (`path_len`): it goes on next frame, and an order searched on walks it
                // has not found would be thrown away
                if self.miss_over.get() {
                    return;
                }
            }
            let build: Vec<f32> = (0..n)
                .map(|m| (jobs[live[m]].busy - own[m]).max(0.0))
                .collect();
            let val: Vec<f32> = (0..n).map(|m| jobs[live[m]].value).collect();
            // the value held back by an order: each step's walk and build, times the value of the jobs still waiting
            // (that step's included)
            let total: f32 = val.iter().sum();
            let held_back = |ord: &[usize], walk: &[Vec<f32>]| -> f32 {
                let mut waiting = total;
                let mut c = 0.0;
                for (step, &m) in ord.iter().enumerate() {
                    let t = if step == 0 {
                        own[m]
                    } else {
                        walk[ord[step - 1]][m]
                    } + build[m];
                    c += t * waiting;
                    waiting -= val[m];
                }
                c
            };
            // without walks the best order is by value per second of the builder's time (the exchange rule: of two
            // jobs side by side, the one with more value per second first), which is how `jobs` comes sorted; the
            // walks are then taken in by moving each job to the place in the order that holds back least, until no
            // move gains. Each move lowers the value held back and the orders are finite, so it ends
            //
            // Every place of a job is priced in one pass over the rest of the order: the steps before the place keep
            // their cost, the steps after it wait on one job more, and only the two walks at the place change. Priced
            // by building each order anew, a sweep took n^3 steps (and n^2 copies of the order): with 130 jobs the
            // search alone was 41 ms of a 111 ms frame (rs273 Glitters replayed, 24:00: `order=41/1`). A move is taken
            // only when the whole order, counted again, holds back less, so the search still ends
            // the walks are asked only where an order goes. Every pair starts at its straight line, which no path is
            // shorter than; the search runs, the walks between the jobs its order puts one after the other are asked of
            // the engine, and it runs again from there until every walk its order takes is the engine's. A move the
            // search turns down on a straight line it would turn down on the longer path too, so the order it ends on
            // can't be bettered by one move on the engine's walks either: the same order as with every pair asked. Asked
            // all, every pick walked n^2 pairs (rs275 replayed, 24:00: `path length@order` 37,491 a minute, 26,224 of
            // them asked again after a building near their course, `q:path_length@order` 8.4 s a minute)
            let mut known = vec![vec![false; n]; n];
            let mut order: Vec<usize> = (0..n).collect();
            let mut cur;
            loop {
            cur = held_back(&order, &walk);
            loop {
                let mut gained = false;
                for from in 0..n {
                    let mut rest = order.clone();
                    let m = rest.remove(from);
                    let r = rest.len();
                    // the rest's own steps: each one's time and the value still waiting when it starts (m's included)
                    let mut t_rest = vec![0.0f32; r];
                    let mut w_rest = vec![0.0f32; r];
                    let mut waiting = total;
                    for s in 0..r {
                        t_rest[s] = if s == 0 {
                            own[rest[0]]
                        } else {
                            walk[rest[s - 1]][rest[s]]
                        } + build[rest[s]];
                        w_rest[s] = waiting;
                        waiting -= val[rest[s]];
                    }
                    // after[s]: the steps past s, each waiting on m too (it is now ahead of them)
                    let mut after = vec![0.0f32; r + 1];
                    for s in (0..r).rev() {
                        after[s] = after[s + 1] + t_rest[s] * (w_rest[s] - val[m]);
                    }
                    let mut before = 0.0f32;
                    let mut best_here: Option<(f32, usize)> = None;
                    for to in 0..=r {
                        if to != from {
                            let w = if to < r { w_rest[to] } else { waiting };
                            let t_m = if to == 0 { own[m] } else { walk[rest[to - 1]][m] } + build[m];
                            let next = if to < r {
                                (walk[m][rest[to]] + build[rest[to]]) * (w_rest[to] - val[m]) + after[to + 1]
                            } else {
                                0.0
                            };
                            let c = before + t_m * w + next;
                            if c < cur && best_here.is_none_or(|b| c < b.0) {
                                best_here = Some((c, to));
                            }
                        }
                        if to < r {
                            before += t_rest[to] * w_rest[to];
                        }
                    }
                    if let Some((_, to)) = best_here {
                        rest.insert(to, m);
                        let c = held_back(&rest, &walk);
                        if c < cur {
                            order = rest;
                            cur = c;
                            gained = true;
                        }
                    }
                }
                if !gained {
                    break;
                }
            }
            let need: Vec<(usize, usize)> = order
                .windows(2)
                .map(|w| (w[0], w[1]))
                .filter(|&(a, b)| !known[a][b])
                .collect();
            if need.is_empty() {
                break;
            }
            for (a, b) in need {
                walk[a][b] = self.travel_secs(g, bd, jobs[live[a]].pos, to_at[a][b]);
                known[a][b] = true;
            }
            // the pick ran out of its share: it goes on next frame, with these walks kept
            if self.miss_over.get() {
                return;
            }
            }
            drop(_order_t);
            // The search above times each job at full supply, alone. A job's time hangs on the others: a Tidal first
            // feeds the lab after it, a lab first drains the energy every later job then waits on (rs145: the lab at
            // 1:08 on 30 energy/s made its first Construction Bot in 71 s; the winner's two Tidals then the lab, one
            // in 13 s - 1415ee6a team 0, 0:53-1:24). So each first job's best order is played forward in the economy
            // simulator, on top of every job under way, and the one that holds the least value back by the times the
            // simulator gives wins: the same measure as the search, with the times the economy allows
            let mut lead = order.first().map_or(0, |&k| live[k]);
            if n > 1 {
                let _plans_t = TimeOnDrop::new(self, "plans");
                let base = self.sim_state(g, &eco);
                let h = self.horizon(g).max(f32::EPSILON);
                let mut tried = Vec::new();
                // every job is tried first, the rest in the search's best order: the search offers a first only where an
                // order through it ends best, and at f=0 it weighed the corner extractor and a Solar but never the middle
                // extractor the winner takes at 0:14 (rs146 f=0, `sim h=1598` with two candidates; 1415ee6a team 0)
                let best = order.clone();
                // where the lab goes is a choice of the plan too: the search priced it on today's energy and put it last
                // (rs150 f=0: `lab v=1240` at the end of every order, so only the lab-first plan made constructors,
                // `b3`, and the rest had the commander build all nine jobs). Each first job is tried with the lab at
                // every step after it
                let lab_m = best
                    .iter()
                    .copied()
                    .find(|&m| self.def(jobs[live[m]].def).is_some_and(|d| d.factory));
                // a plan: `f0` first, the lab `lab_at` steps after it (where the search's order has it when unset), the
                // rest in the search's order
                let plan = |f0: usize, lab_at: Option<usize>| -> Vec<usize> {
                    let rest: Vec<usize> = best
                        .iter()
                        .copied()
                        .filter(|&m| m != f0 && Some(m) != lab_m)
                        .collect();
                    match lab_m.filter(|&l| l != f0) {
                        Some(l) => {
                            let at = lab_at
                                .unwrap_or_else(|| {
                                    best.iter()
                                        .take_while(|&&m| m != l)
                                        .filter(|&&m| m != f0)
                                        .count()
                                })
                                .min(rest.len());
                            let mut o = vec![f0];
                            o.extend_from_slice(&rest[..at]);
                            o.push(l);
                            o.extend_from_slice(&rest[at..]);
                            o
                        }
                        None => std::iter::once(f0).chain(rest.iter().copied()).collect(),
                    }
                };
                // the share a lone extractor is held at against the raid (spot_hold)
                let spot_held = self.spot_hold(g).0;
                // the open extractor spots (where, metal) for the lab's constructors, by the extractor they build: the
                // frame's own, the same for every plan. Asked again in each plan, each spot walked every unit and asked
                // the engine whether it can be built (rs266 1:00 replayed: `plans.expand=439/275` of a 462 ms frame)
                #[allow(clippy::type_complexity)]
                let open_spots: std::cell::RefCell<Option<(i32, Vec<(Vec3, f32)>)>> =
                    std::cell::RefCell::new(None);
                let eval_now = |order: &[usize]| -> Option<(f32, String)> {
                    let _te = TimeOnDrop::new(self, "plans.eval");
                    let mut st = base.clone();
                    let k0 = base.flows.len();
                    let mut ok = true;
                    for (step, &m) in order.iter().enumerate() {
                        let Some(b) = self.def(jobs[live[m]].def) else {
                            ok = false;
                            break;
                        };
                        let at = if step == 0 {
                            jobs[live[m]].pos
                        } else {
                            next(&jobs[live[m]], jobs[live[order[step - 1]]].pos)
                        };
                        // a frame of ours standing there is resumed, only what is left of it to build (rs149 0:50: the
                        // lab frame just placed at the corner priced afresh in every plan, dropped for the Tidal by
                        // 1.1%, `3925` against `3883`, and left to die at 1:01)
                        let foot = (b.xsize.max(b.zsize) * 8) as f32;
                        let part = self
                            .world
                            .own
                            .values()
                            .filter(|q| !q.done && q.def == b.id && q.pos.d2(&at) <= foot)
                            .map(|q| (q.hp / b.health.max(f32::EPSILON)).clamp(0.0, 1.0))
                            .fold(0.0, f32::max);
                        let _tj = TimeOnDrop::new(self, "plans.flow");
                        st.flows.push(self.job_flow(
                            g,
                            bd.build_speed,
                            bd.build_speed,
                            b,
                            at,
                            0.0,
                            part,
                        ));
                    }
                    if !ok {
                        return None;
                    }
                    // the builders: the commander, and the constructors the plan's lab makes for the jobs still
                    // waiting (sim::Crew). The lab makes the constructor that puts most build power up per metal
                    // (unit facts); it walks from the lab at its own speed
                    let lab = order
                        .iter()
                        .position(|&m| self.def(jobs[live[m]].def).is_some_and(|d| d.factory));
                    let con = lab
                        .and_then(|l| self.def(jobs[live[order[l]]].def))
                        .and_then(|ld| {
                            ld.options
                                .iter()
                                .filter_map(|&o| self.def(o))
                                // one that can build an extractor: the most build power per metal alone was a
                                // Lazarus (armrectr), which builds none (rs172 decide). (The Construction Bot builds
                                // no Tidal: the crew doesn't yet know which builder can take which job.)
                                .filter(|d| {
                                    d.builder
                                        && d.mobile
                                        && d.build_speed > 0.0
                                        && d.speed > 0.0
                                        && d.options
                                            .iter()
                                            .any(|&o| self.def(o).is_some_and(|x| x.is_mex()))
                                })
                                .max_by(|a, b| {
                                    (a.build_speed / a.value(self.defs.e_per_m).max(f32::EPSILON))
                                        .total_cmp(
                                            &(b.build_speed
                                                / b.value(self.defs.e_per_m).max(f32::EPSILON)),
                                        )
                                })
                        });
                    let crew = crate::brain::sim::Crew {
                        pool: (k0..k0 + order.len()).collect(),
                        first_walk: order.iter().map(|&m| own[m]).collect(),
                        walk: order
                            .iter()
                            .map(|&a| {
                                order
                                    .iter()
                                    .map(|&b| if a == b { 0.0 } else { walk[a][b] })
                                    .collect()
                            })
                            .collect(),
                        lab: con.and(lab),
                        unit_m: con.map_or(0.0, |d| d.cost_m),
                        power: con
                            .map_or(0.0, |d| d.build_speed / bd.build_speed.max(f32::EPSILON)),
                        slow: con.map_or(1.0, |d| bd.speed / d.speed.max(f32::EPSILON)),
                    };
                    let out = {
                        let _ts = TimeOnDrop::new(self, "plans.sim");
                        st.run_crew(h, &crew)
                    };
                    // what the plan has realized by the horizon: each job its value for the share of the horizon it
                    // stands (the search's measure, value x seconds waited, turned around); a lab, what it makes. Its
                    // own value was priced on today's energy (rs146 f=0: `lab v=1240 [eFree=0.6 made=1756]`, the
                    // Tidals the plan puts up before it unseen); here it makes what the plan's energy and metal let it:
                    // the metal it spends producing, at what our spending turns a metal into
                    // the lab's part apart, logged (`made=`): what the plan's value rests on is read from the log, not
                    // guessed (owner, 2026-12-01: "always have feedback")
                    // and what our standing labs make in the same plan: a new lab's metal comes out of theirs when metal is
                    // short (the run slows every flow by one share), so counted for the new lab alone, a second Bot Lab
                    // read as made from nothing (rs207 f=8955: `lab@2288,1424:got=22285 made=20992` against
                    // `mex@1096,632:got=18656`, metal 118/1150 at 8.5 income; a third at f=10515, both while BARb had one
                    // lab and 6 constructors) - the same as the lab pick's own (#139)
                    let mine: f32 = (0..k0)
                        .filter(|&i| base.flows[i].left.is_infinite())
                        .map(|i| out.stood[i] * eco.use_m)
                        .sum();
                    let made: f32 = order
                        .iter()
                        .enumerate()
                        .filter(|(_, &m)| self.def(jobs[live[m]].def).is_some_and(|d| d.factory))
                        .map(|(step, _)| out.stood[k0 + step] * eco.use_m)
                        .sum::<f32>()
                        + mine;
                    let got: f32 = order
                        .iter()
                        .enumerate()
                        .map(|(step, &m)| {
                            let i = k0 + step;
                            if self.def(jobs[live[m]].def).is_some_and(|d| d.factory) {
                                // each metal of fighters for the share of the horizon it stands, as every job (sim
                                // Out::stood)
                                out.stood[i] * eco.use_m
                            } else if order[..step].contains(&m) {
                                // a second of the same, built beside the first: worth what it lets the rest do, which
                                // the times of the others show
                                0.0
                            } else {
                                // from when it holds something (a tower: when a raid can be there), not before
                                val[m] * (1.0 - out.done[i].max(jobs[live[m]].from).min(h) / h)
                            }
                        })
                        .sum::<f32>()
                        + mine;
                    // the lab's constructors take the open extractor spots the plan leaves (the commander's own are
                    // in the order), one after another from the lab, each from when it is made: what an early lab
                    // buys. The crew makes constructors only for the plan's own jobs, so a lab's worth was its
                    // fighters and its first constructor, and the plans that put it after three Tidals read best
                    // (rs172: `lab@2384,1408:got=5687[lab0 b1]` against 6150, lab at 2:13, one extractor by 3:00;
                    // the winner 1415ee6a's constructor took the corner at 2:54, its lab done at 1:10)
                    let _tx = TimeOnDrop::new(self, "plans.expand");
                    let expand: f32 = lab
                        .zip(con)
                        .and_then(|(l, cd)| {
                            let ld = self.def(jobs[live[order[l]]].def)?;
                            let mx = cd
                                .options
                                .iter()
                                .filter_map(|&o| self.def(o))
                                .filter(|d| d.is_mex())
                                .max_by(|a, b| a.extracts.total_cmp(&b.extracts))?;
                            let at = jobs[live[order[l]]].pos;
                            let mut free = out.done[k0 + l];
                            if !free.is_finite() {
                                return None;
                            }
                            let each = cd.build_time / ld.build_speed.max(f32::EPSILON);
                            let tb = mx.build_time / cd.build_speed.max(f32::EPSILON);
                            // open spots, nearest the lab first; one the order already takes stands from when the
                            // order has it done, and a constructor adds only what it gets there sooner. Left out,
                            // a spot the commander's list held dropped from the lab's worth: rs174 f=525, the corner
                            // `mex@2976,32` (5.2 metal/s) joined the list, x fell 15866 -> 8617, a plan with the lab
                            // fifth won by 2.6% and the lab stood at 1:55 900 out (the order had that extractor at 225 s)
                            let mut cache = open_spots.borrow_mut();
                            if cache.as_ref().is_none_or(|c| c.0 != mx.id) {
                                let x = self.extractors();
                                *cache = Some((
                                    mx.id,
                                    self.spots
                                        .iter()
                                        .filter(|sp| self.spot_open_in(g, sp, mx.id, &x))
                                        .map(|sp| (sp.pos, sp.metal))
                                        .collect(),
                                ));
                            }
                            // the order's extractors (where, when done), walked at each spot
                            let r = g.extractor_radius().max(1.0);
                            let mexes: Vec<(Vec3, f32)> = order
                                .iter()
                                .enumerate()
                                .filter(|(_, &m)| {
                                    self.def(jobs[live[m]].def).is_some_and(|d| d.is_mex())
                                })
                                .map(|(step, &m)| (jobs[live[m]].pos, out.done[k0 + step].min(h)))
                                .collect();
                            let mut spots: Vec<(f32, f32, f32)> = cache
                                .as_ref()
                                .map_or(&[][..], |c| &c.1[..])
                                .iter()
                                .map(|&(pos, metal)| {
                                    let by_order = mexes
                                        .iter()
                                        .filter(|(p, _)| p.d2(&pos) < r)
                                        .map(|&(_, d)| d)
                                        .fold(h, f32::min);
                                    (
                                        pos.d2(&at) / cd.speed.max(f32::EPSILON),
                                        metal * mx.extracts,
                                        by_order,
                                    )
                                })
                                .collect();
                            drop(cache);
                            spots.sort_by(|a, b| a.0.total_cmp(&b.0));
                            let mut sum = 0.0;
                            for (walk_s, gm, by_order) in spots {
                                // one constructor per spot, made one after another, sent where it gains
                                let done = free + each + walk_s + tb;
                                let gain = (by_order - done).max(0.0);
                                if gain > 0.0 {
                                    free += each;
                                    sum += gm * eco.p_m * spot_held * gain;
                                }
                            }
                            Some(sum)
                        })
                        .unwrap_or(0.0);
                    let got = got + expand;
                    let held = -got;
                    let lab_at = order
                        .iter()
                        .position(|&m| Some(m) == lab_m)
                        .map_or("-".to_string(), |p| p.to_string());
                    Some((
                        held,
                        format!(
                            "lab{lab_at} b{} made={made:.0} x={expand:.0} ",
                            out.builders
                        ) + &out.done[k0..]
                            .iter()
                            .map(|d| {
                                if d.is_finite() {
                                    format!("{d:.0}")
                                } else {
                                    "-".into()
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(","),
                    ))
                };
                // the same order is the same plan: the rounds and the energy copies below meet the same orders again,
                // and a pick cut short (`may_miss`) meets on the next frame those it already played. Kept for the
                // builder until its pick ends, by the jobs' kind and site (the job list is drawn again each frame)
                let eval = |order: &[usize]| -> Option<(f32, String)> {
                    let key: Vec<(i32, u32, u32)> = order
                        .iter()
                        .map(|&m| {
                            let j = &jobs[live[m]];
                            (j.def, j.pos.x.to_bits(), j.pos.z.to_bits())
                        })
                        .collect();
                    {
                        let mut c = self.plan_seen.borrow_mut();
                        if c.0 != bid {
                            *c = (bid, Default::default());
                        }
                        if let Some(r) = c.1.get(&key) {
                            return r.clone();
                        }
                    }
                    // a plan plays its order's jobs in the economy: its cost is by the jobs it holds, charged as one, a
                    // late plan of many jobs ran over the frame (rs273 replayed 24:00: 68 plans 47 ms on one frame,
                    // 0.69 ms each against 0.41 for one)
                    if !self.may_take(PLAN, order.len().max(1) as i64) {
                        return None;
                    }
                    let r = eval_now(order);
                    if !self.miss_over.get() {
                        self.plan_seen.borrow_mut().1.insert(key, r.clone());
                    }
                    r
                };
                // energy is repeated beside the first while the plan gains by it: one Tidal can't feed a lab that
                // produces all along, and one site entered the order once (rs151 f=0: Tidal first, the lab done at
                // 50 s, the next job at 133 s on its draw; the winner's second Tidal went up at 1:12 and five stood by
                // 5:00, 1415ee6a team 0). A copy is added after each energy job in turn, the best kept, until none
                // gains
                // every job first and the lab at every step after it is n^2 runs of the economy, each with its energy
                // copies: 530 ms a pick at 1:00 on Comet Catcher Remake with 12 jobs (rs264 decide, `plans=2131/4`),
                // and the opening froze. The two choices are searched in turn instead: each job first with the lab
                // where the plan has it, then the lab at every step after the best first, again while the best plan
                // still gains (each round must hold back less than the last, so it ends)
                let mut lab_at: Option<usize> = None;
                let mut won: Option<(f32, Vec<usize>, (f32, String))> = None;
                loop {
                    let mut round: Option<(f32, Vec<usize>, (f32, String))> = None;
                    let mut firsts: Vec<Vec<usize>> = (0..n).map(|f0| plan(f0, lab_at)).collect();
                    if let Some((_, o, _)) = &won {
                        // the lab at every step after the best first so far
                        let f0 = o[0];
                        if let Some(l) = lab_m.filter(|&l| l != f0) {
                            let len = best.iter().filter(|&&m| m != f0 && m != l).count();
                            firsts.extend((0..=len).map(|at| plan(f0, Some(at))));
                        }
                    }
                    for o in firsts {
                        let Some(r) = eval(&o) else { continue };
                        tried.push((o[0], r.0, "e+0 ".to_string() + &r.1));
                        if round.as_ref().is_none_or(|b| r.0 < b.0) {
                            round = Some((r.0, o, r));
                        }
                    }
                    let Some(rb) = round else { break };
                    if won.as_ref().is_some_and(|w| rb.0 >= w.0) {
                        break;
                    }
                    lab_at = lab_m
                        .filter(|&l| l != rb.1[0])
                        .and_then(|l| rb.1.iter().skip(1).position(|&m| m == l));
                    won = Some(rb);
                }
                // energy copies on each first job's plan, the lab where the search put it: a copy can turn which first
                // is best (rs264 f=0: copies on the winner alone took a Tidal first, `energy:got=29653[e+2]`, where the
                // extractor first with its copies had led)
                let lab_at = won.as_ref().and_then(|(_, o, _)| {
                    lab_m
                        .filter(|&l| l != o[0])
                        .and_then(|l| o.iter().skip(1).position(|&m| m == l))
                });
                for f0 in 0..n {
                    let mut order = plan(f0, lab_at);
                    let Some(mut cur) = eval(&order) else {
                        continue;
                    };
                    loop {
                        let mut better: Option<(Vec<usize>, (f32, String))> = None;
                        // a copy put anywhere in a run of the same job is the same order: tried once a run, the
                        // first of it, as before. Tried after every copy, the copies ran the economy the square of their
                        // number of times (rs266 25:00 replayed: `e+38`, one 463 ms frame of `plans`)
                        for (p, &m) in order
                            .iter()
                            .enumerate()
                            .filter(|(_, &m)| jobs[live[m]].what == "energy")
                            .filter(|&(p, &m)| p == 0 || order[p - 1] != m)
                        {
                            let mut o = order.clone();
                            o.insert(p + 1, m);
                            if let Some(r) = eval(&o) {
                                if r.0 < better.as_ref().map_or(cur.0, |b| b.1 .0) {
                                    better = Some((o, r));
                                }
                            }
                        }
                        match better {
                            Some((o, r)) => {
                                order = o;
                                cur = r;
                            }
                            None => break,
                        }
                    }
                    let extra = order.len()
                        - order
                            .iter()
                            .enumerate()
                            .filter(|(k, m)| !order[..*k].contains(m))
                            .count();
                    tried.push((order[0], cur.0, format!("e+{extra} ") + &cur.1));
                }
                // cut short: the plans played so far are kept, the search goes on next frame
                if self.miss_over.get() {
                    return;
                }
                if let Some(&(f0, _, _)) = tried.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
                    // the best plan for each first job
                    let mut tops: Vec<&(usize, f32, String)> = Vec::new();
                    for t in &tried {
                        match tops.iter_mut().find(|x| x.0 == t.0) {
                            Some(x) => {
                                if t.1 < x.1 {
                                    *x = t;
                                }
                            }
                            None => tops.push(t),
                        }
                    }
                    let shown: Vec<String> = tops
                        .iter()
                        .map(|(f, v, d)| {
                            format!(
                                "{}@{:.0},{:.0}:got={:.0}[{d}]",
                                jobs[live[*f]].what, jobs[live[*f]].pos.x, jobs[live[*f]].pos.z, -v
                            )
                        })
                        .collect();
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={bid} sim h={h:.0} {} -> {} | from {}",
                        g.frame,
                        shown.join(" "),
                        jobs[live[f0]].what,
                        base.line()
                    ));
                    lead = live[f0];
                }
            }
            // the search's inputs and answer: the best order in full and its cost, against the best order that starts with
            // the ratio leader (rs142: no `first` at f=0 and the commander walked to the corner again, while the four jobs
            // shown in the pick put the middle extractor first; the pick shows only the top jobs, so the log could not
            // tell which others the order weighed)
            if n > 1 {
                {
                    // ratio_first: the order by value per second alone, before the walks moved any job
                    let lead0 = held_back(&(0..n).collect::<Vec<_>>(), &walk);
                    let names: Vec<String> = order
                        .iter()
                        .map(|&m| {
                            format!(
                                "{}@{:.0},{:.0}(v={:.0} b={:.0} w={:.0})",
                                jobs[live[m]].what,
                                jobs[live[m]].pos.x,
                                jobs[live[m]].pos.z,
                                val[m],
                                build[m],
                                own[m]
                            )
                        })
                        .collect();
                    g.log(&format!("[ANV-ORDER] f={} u={bid} n={n} best={cur:.0} ratio_first={lead0:.0} order {}", g.frame, names.join(" > ")));
                    // the lab in our best order while we have none: walks and builds up to it, in order
                    let no_lab = !self
                        .world
                        .own
                        .values()
                        .any(|o| self.def(o.def).is_some_and(|d| d.factory && !d.mobile));
                    if no_lab {
                        let mut at = seconds(g.frame);
                        let mut prev: Option<usize> = None;
                        for &m in &order {
                            at += prev.map_or(own[m], |k| walk[k][m]) + build[m];
                            prev = Some(m);
                            if self.def(jobs[live[m]].def).is_some_and(|d| d.factory) {
                                self.plan_lab.set(Some(at));
                                break;
                            }
                        }
                    }
                }
            }
            // a plan is carried out: the job the last plan put next goes next while it is still offered. Each pick
            // weighed again put one more cheap job before the lab, the plans within 1-3% of each other, and the lab
            // that led every order from 0:17 on came at 4:27 (rs176: `lab@2384,1408 v=7018` second at f=510, 855,
            // 1410, 2145, 2490, 2775, 3105, each time after a Solar, a Tidal or a converter `first`)
            if let Some((pd, pp)) = self.plan_next.remove(&bid) {
                let r = self
                    .def(pd)
                    .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                // - while the fresh search still has it in its best order: a plan it dropped is a plan that changed,
                // not one more cheap job put before it (rs207 f=8970: the search put a Construction Turret first and
                // left the second Bot Lab out, `nano@2312,1416(v=7203) > convert > mex`, and the lab planned 15 frames
                // earlier went first anyway; two labs and no turret against BARb's one and a turret)
                let kept = (!order.is_empty()).then(|| order.clone()).is_some_and(|o| {
                    o.iter()
                        .any(|&m| jobs[live[m]].def == pd && jobs[live[m]].pos.d2(&pp) <= r)
                });
                if let Some(i) = jobs
                    .iter()
                    .position(|j| j.def == pd && j.pos.d2(&pp) <= r)
                    .filter(|_| kept)
                {
                    if i != lead {
                        g.log(&format!(
                            "[ANV-ORDER] f={} u={bid} {}@{:.0},{:.0} next as planned",
                            g.frame, jobs[i].what, jobs[i].pos.x, jobs[i].pos.z
                        ));
                        lead = i;
                    }
                }
            }
            let planned = (!order.is_empty())
                .then(|| order.clone())
                .and_then(|o| o.into_iter().map(|m| live[m]).find(|&i| i != lead))
                .map(|i| (jobs[i].def, jobs[i].pos));
            match planned {
                Some(x) => {
                    self.plan_next.insert(bid, x);
                }
                None => {
                    self.plan_next.remove(&bid);
                }
            }
            // the plan: the rest of the best order after the lead, each job at the site it goes up from the one before
            if let Some(lk) = live.iter().position(|&i| i == lead) {
                // the builder's def held apart from self: the steps asked below go through self's walk cache
                let bd = &bd_own;
                let mut prev = lk;
                let mut t = jobs[lead].busy;
                let mut seq = std::collections::VecDeque::new();
                for &m in order.iter().filter(|&&m| m != lk) {
                    let mut j = jobs[live[m]].clone();
                    j.pos = to_at[prev][m];
                    // a step the search's order didn't take (the lead taken out of it) is asked here: the plan follows
                    // engine walks, never a straight line
                    if !known[prev][m] {
                        walk[prev][m] = self.travel_secs(g, bd, jobs[live[prev]].pos, to_at[prev][m]);
                        known[prev][m] = true;
                    }
                    j.busy = walk[prev][m] + build[m];
                    t += j.busy;
                    let safe = self.foe_reach(g, j.pos) >= t;
                    seq.push_back((j, safe));
                    prev = m;
                }
                new_plan = (!seq.is_empty()).then_some(seq);
            }
            if lead > 0 {
                let j = jobs.remove(lead);
                g.log(&format!(
                    "[ANV-ORDER] f={} u={bid} {}@{:.0},{:.0} first: the others wait least after it",
                    g.frame, j.what, j.pos.x, j.pos.z
                ));
                jobs.insert(0, j);
            }
        }
        // a wreck worth more a second of the builder's time than the job that leads goes first (the jobs are ranked
        // by value a second busy, and so is the wreck)
        let lead_rate = jobs
            .iter()
            .find(|j| j.value > 0.0)
            .map(|j| (j.value / j.busy.max(f32::EPSILON), j.what));
        let wreck = self.reclaim_best(g, &eco, bid);
        let wreck_rate = wreck.as_ref().map(|x| x.2 / x.3.max(f32::EPSILON));
        if let Some((f, p, v, busy, note)) = wreck {
            let rate = v / busy.max(f32::EPSILON);
            if lead_rate.is_none_or(|(lr, _)| rate > lr) {
                g.log(&format!(
                    "[ANV-RECLAIM] f={} u={bid} feature {f} at ({:.0},{:.0}) v={v:.0} t={busy:.0} rate={rate:.1} over {} {note}",
                    g.frame,
                    p.x,
                    p.z,
                    lead_rate.map_or("nothing pays".to_string(), |(lr, w)| format!("{w} rate={lr:.1}"))
                ));
                g.reclaim_feature(bid, f, 0);
                self.claims.retain(|c| c.2 != bid);
                self.plan_next.remove(&bid);
                if let Some(o) = self.world.own.get_mut(&bid) {
                    o.job = Job::Reclaim(p);
                    o.job_frame = g.frame;
                    o.spend = 0.0;
                }
                return;
            }
        }
        if helping && !jobs.iter().any(|j| j.value > 0.0) {
            if let Some(o) = self.world.own.get_mut(&bid) {
                if matches!(o.job, Job::Assist(_)) {
                    o.job_frame = g.frame;
                } else {
                    // on an order that is no job of ours (a guard, a walk): weighed, and nothing came up
                    self.found_nothing.insert(bid, g.frame);
                }
            }
            return;
        }
        // the top three, then the best of each other kind (why a kind lost is in its line)
        let mut shown: Vec<&Pick> = jobs.iter().take(3).collect();
        for j in &jobs {
            if !shown.iter().any(|s| s.what == j.what) {
                shown.push(j);
            }
        }
        let top: Vec<String> = shown
            .iter()
            .map(|j| {
                format!(
                    "{}:{}@{:.0},{:.0} v={:.0} t={:.0}{}",
                    j.what,
                    self.def(j.def).map(|d| d.name.as_str()).unwrap_or("?"),
                    j.pos.x,
                    j.pos.z,
                    j.value,
                    j.busy,
                    j.note
                )
            })
            .collect();
        g.log(&format!(
            "[ANV-PICK] f={} u={} H={:.0} pM={:.2} pE={:.3} dem={:.1}/{:.1} upkeep={:.1} mInc={:.1} mFull={:.1} spend={:.1} room={:.0} nosite={} | {}",
            g.frame, bid, self.horizon(g), eco.p_m, eco.p_e, eco.dem_m, eco.dem_e, eco.e_upkeep, eco.m_inc, eco.m_full, eco.spend_m, eco.m_sto - eco.m_cur,
            self.site_miss.borrow().iter().filter_map(|&i| self.def(i).map(|d| d.name.clone())).collect::<Vec<_>>().join(","), top.join(" | ")
        ));
        let Some(j) = jobs.into_iter().find(|j| j.value > 0.0) else {
            self.help(g, bid, &eco);
            return;
        };
        if let Some((why, pd, pp)) = self.plan_was.remove(&bid) {
            let foot = self.def(pd).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            let same = j.def == pd && j.pos.d2(&pp) <= foot;
            g.log(&format!(
                "[ANV-PLAN] f={} u={bid} replanned ({why}): {} {}@{:.0},{:.0} (planned {}@{:.0},{:.0})",
                g.frame,
                if same { "same job" } else { "other job" },
                self.def(j.def).map_or("?", |d| d.name.as_str()),
                j.pos.x,
                j.pos.z,
                self.def(pd).map_or("?", |d| d.name.as_str()),
                pp.x,
                pp.z
            ));
        }
        if let Some(seq) = new_plan {
            let class = self.eco_class(g, &eco);
            self.plans.insert(
                bid,
                Plan { jobs: seq, gen: self.plan_gen, wreck_gen: self.wreck_gen, wreck_rate, eco: class, frame: g.frame },
            );
        }
        self.issue_job(g, bid, j);
    }

    /// The job given to the builder: the order, its watch, the claim on the site and the builder's spend
    fn issue_job(&mut self, g: &mut Game, bid: i32, j: Pick) {
        let facing = self.facing_for(j.def, j.pos);
        let ret = g.build(bid, j.def, j.pos, facing, 0);
        // what the engine said to the order, and whether the unit holds it at once (rs080: 106 orders gone at the
        // next slow update with can_build=true, the builder not moved)
        // (an AI's order reaches the unit through the net a frame or more later: whether it holds it is watched
        // frame by frame in on_frame)
        if ret != 0 {
            g.log(&format!(
                "[ANV-ORDER] f={} u={bid} build {} at ({:.0},{:.0},{:.0}) ret={ret}",
                g.frame,
                self.def(j.def).map_or("?", |d| d.name.as_str()),
                j.pos.x,
                j.pos.y,
                j.pos.z
            ));
        }
        self.order_watch.retain(|w| w.0 != bid);
        // and an order of its read as lost: the new one replaces its queue, so the same build held later is this order,
        // not that one arriving (rs213 f=8700-9877: an extractor at (1096,1272) read as lost, the job idle at f=9335,
        // ordered again by a later pick and held: `late order ... held after 1177 frames`, and `order_delay` read 39 s
        // for the rest of the game)
        self.order_late.retain(|l| l.0 != bid);
        self.order_watch
            .push((bid, g.frame, j.def, j.pos, false, false));
        self.claims.push((j.def, j.pos, bid));
        self.leave_claim.remove(&bid);
        let cost = self.def(j.def).map(|d| d.cost_m).unwrap_or(0.0);
        let worth = self
            .def(j.def)
            .map(|d| d.value(self.defs.e_per_m))
            .unwrap_or(0.0)
            .max(f32::EPSILON);
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::Build {
                def: j.def,
                pos: j.pos,
            };
            o.job_frame = g.frame;
            o.spend = cost / j.busy.max(f32::EPSILON);
            // at face value: a job priced by pM or pE (which come from these records) would feed its own price
            o.vpm = (j.face.max(0.0) + worth) / worth;
        }
    }

    /// The wreck or rock most worth this builder's time: what reclaiming it yields (metal at pM, energy at pE) over the
    /// walk and the reclaim (the feature's reclaim time left over the builder's reclaim speed, engine facts), taken
    /// only where no seen fighter of theirs can reach it before the builder is done. Players reclaim the wrecks after a
    /// fight: the winner's commander took the Solar wrecks by its base at 2:52-3:55, 93 metal each, and Construction
    /// Bots area-reclaimed the field at 7:04-9:42 (1415ee6a team 0, Hooked); we never reclaimed, and BARb's Necros
    /// raised our wrecks instead (rs192: 34 resurrect orders from 4:12, reclaim income 39/s at 10:00). Returns
    /// (feature, its place, value, seconds busy, note).
    fn reclaim_best(
        &self,
        g: &mut Game,
        eco: &Eco,
        bid: i32,
    ) -> Option<(i32, Vec3, f32, f32, String)> {
        let _scope = crate::tape::Scope::new("reclaim_best");
        let o = self.world.own.get(&bid)?;
        let b = self.def(o.def)?;
        if !b.can_reclaim || b.reclaim_speed <= 0.0 || b.speed <= 0.0 {
            return None;
        }
        let h = self.horizon(g);
        let at = o.pos;
        // as far as it can walk within the horizon: a wreck past that is not reclaimed in it
        let feats = g.features_in(at, b.speed * h);
        // taken by another builder of ours already (its job is that wreck)
        let taken: Vec<Vec3> = self
            .world
            .own
            .values()
            .filter(|q| q.id != bid)
            .filter_map(|q| match q.job {
                Job::Reclaim(p) => Some(p),
                _ => None,
            })
            .collect();
        // the most a wreck's value can be below, taken by the horizon: what is kept grows with the time busy, so it is at
        // most what is kept over the whole horizon; denied is at most all its metal; the risk is never below none. Bound
        // by its whole metal and energy, a start among rocks (All That Glitters) priced every one above the store's room
        // and the search walked and risk-priced every rock: 53 ms of one 59 ms frame (vfy280 replayed, f=69)
        let room_m = (eco.dem_m - eco.m_inc).max(0.0) * h + (eco.m_sto - eco.m_cur).max(0.0);
        let room_e = (eco.dem_e - eco.e_inc).max(0.0) * h + (eco.e_sto - eco.e_cur).max(0.0);
        // the wrecks worth anything and free, as the log has counted them (`feats=`)
        let mut worth = 0usize;
        // ranked on what was last read of each (`feature_kept`: content, place, share left), no question asked: the share
        // only falls, so the share kept bounds the value from above; only those the search weighs below are asked now
        // (every rock in reach asked at every pick was 40,000-100,000 questions a minute, rs278 tape_0)
        let mut cand: Vec<(f32, i32, Vec3, f32, f32)> = feats
            .into_iter()
            .filter_map(|f| {
                let (m1, e1, t1, lk) = g.feature_kept(f)?;
                let (m, e) = (m1 * lk, e1 * lk);
                let v = m * eco.p_m + e * eco.p_e;
                if v <= 0.0 {
                    return None;
                }
                let p = g.feature_pos(f);
                if taken.iter().any(|t| t.d2(&p) <= f32::EPSILON) {
                    return None;
                }
                worth += 1;
                // the straight walk bounds the path from below: busy is at least this, and past the horizon it is
                // never taken (below)
                let tt0 = (at.d2(&p) - b.build_distance).max(0.0) / b.speed;
                if tt0 > h {
                    return None;
                }
                let tfull = t1 / b.reclaim_speed;
                let deny = self.their_builder_reach(p) <= h;
                // the rate at a share l: what is kept (capped by the room) and denied over the walk and the reclaim. Over
                // the shares it may hold now (0..the share kept, and busy within the horizon) it is highest at the share
                // kept or where a cap starts to bind: its bound is the most of those
                let rate = |l: f32| {
                    let most = ((m1 * l).min(room_m) + if deny { m1 * l } else { 0.0 }) * eco.p_m + (e1 * l).min(room_e) * eco.p_e;
                    most / (tt0 + tfull * l).max(f32::EPSILON)
                };
                let lmax = if tfull > 0.0 { lk.min((h - tt0) / tfull) } else { lk };
                if lmax <= 0.0 {
                    return None;
                }
                let mut bound = rate(lmax);
                for l in [room_m / m1.max(f32::EPSILON), room_e / e1.max(f32::EPSILON)] {
                    if l > 0.0 && l < lmax {
                        bound = bound.max(rate(l));
                    }
                }
                if bound <= 0.0 {
                    return None;
                }
                Some((bound, f, p, v, tfull * lk))
            })
            .collect();
        cand.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut best: Option<(i32, Vec3, f32, f32, String)> = None;
        let mut best_rate = 0.0f32;
        let n = worth;
        // the commander's walk to a wreck risks the game as its walk to a site does: reclaim was the one job priced
        // without it, and the commander walked alone to wrecks on their side, `over nothing pays foe=inf`, 900 from our
        // army, and died there to their commander (rs244 f=24060-24565, (644,648) to (109,970))
        let com = b.commander.then(|| {
            let (_, raider, ready) = self.spot_hold(g);
            (self.at_stake(g, eco, b), self.com_hold(), raider, ready)
        });
        for (bound, f, p0, _, _) in cand {
            if bound <= best_rate {
                break;
            }
            // first what the place last read decides: the reclaim takes no less than nothing, so busy is at least the walk,
            // and a wreck whose walk alone outlasts the horizon, or that a foe reaches before the walk ends, is out whatever
            // its share is now. Asking every weighed wreck's share first was 18,027 questions in one minute with 17,989 of
            // them the answer they had (rs275 replayed, minute 34, `Feature_getReclaimLeft@reclaim_best`)
            let tt0 = self.travel_secs(g, b, at, p0);
            if !tt0.is_finite() || tt0 > h {
                continue;
            }
            let reach0 = self.foe_reach(g, p0);
            if reach0 <= tt0 {
                continue;
            }
            // asked now: the share left may have fallen and the wreck been shoved since they were read
            let tr = g.feature_reclaim_time(f) / b.reclaim_speed;
            let p = g.feature_pos(f);
            let moved = p.d2(&p0) > f32::EPSILON;
            let tt = if moved { self.travel_secs(g, b, at, p) } else { tt0 };
            let busy = tt + tr;
            if !busy.is_finite() || busy > h {
                continue;
            }
            let reach = if moved { self.foe_reach(g, p) } else { reach0 };
            if reach <= busy {
                continue;
            }
            // only what something spends is worth anything, as an extractor's metal is valued in `options`: what our
            // spenders draw beyond the income over the time it takes, plus the room left in the store (rs199: 1296 of
            // the 2342 metal reclaimed went into a full store; f=15990 our own lab's wreck taken `over lab rate=3.2` at
            // 1150/1150). `v` above, uncapped, stays the bound the sort breaks on: the cap only lowers a rate
            let (m, e) = g.feature_value(f);
            let keep_m =
                m.min((eco.dem_m - eco.m_inc).max(0.0) * busy + (eco.m_sto - eco.m_cur).max(0.0));
            let keep_e =
                e.min((eco.dem_e - eco.e_inc).max(0.0) * busy + (eco.e_sto - eco.e_cur).max(0.0));
            // and a wreck their builders walk to within the horizon is metal they take if we leave it: taking it denies
            // them all of it, whether our store has room or not (rs208: BARb's Construction Vehicles and commander reclaimed
            // about 1800 metal of wrecks on their side, a sixth of all it made, while ours were valued at the room left in
            // our store)
            // ...unless our fighters get there first: a wreck their builder walks to under our guns is not theirs (rs209:
            // all 50 picks read `deny` at full metal, 41 of them in our base, `t_them=14-42` from theirs)
            let t_them = self.their_builder_reach(p);
            let t_ours = self.our_guard_reach(p);
            let deny_m = if t_them <= h && t_them < t_ours {
                m
            } else {
                0.0
            };
            let (risk, army_d) = com.map_or((0.0, f32::NAN), |(stake, hold, raider, ready)| {
                let army_d = self
                    .army
                    .members
                    .iter()
                    .filter_map(|u| self.world.own.get(u))
                    .map(|q| q.pos.d2(&p))
                    .fold(f32::INFINITY, f32::min);
                (
                    self.com_risk(g, b, o.def, at, p, busy, stake, hold, (ready, raider))
                        .0,
                    army_d,
                )
            });
            let v = (keep_m + deny_m) * eco.p_m + keep_e * eco.p_e - risk;
            let rate = v / busy.max(f32::EPSILON);
            if rate > best_rate {
                best_rate = rate;
                best = Some((
                    f,
                    p,
                    v,
                    busy,
                    format!("[walk={tt:.0} reclaim={tr:.0} foe={reach:.0} kept={keep_m:.0}/{m:.0} deny={deny_m:.0} t_them={t_them:.0} t_ours={t_ours:.0} feats={n} com_risk={risk:.0} army_d={army_d:.0}]"),
                ));
            }
        }
        best
    }

    /// No job pays: add build power where it is spent - the nearest unfinished building of ours, else a lab.
    fn help(&mut self, g: &mut Game, bid: i32, eco: &Eco) {
        let _scope = crate::tape::Scope::new("help");
        let Some((p, bdef)) = self.world.own.get(&bid).map(|o| (o.pos, o.def)) else {
            return;
        };
        // the commander's help is a walk like its jobs, priced the same way (`com_risk`, along the engine's path): it
        // adds at most what is left to build of the building, and a finished lab adds through the unit it is making,
        // which is a candidate itself. Sent to the nearest by the straight line, the commander went to assist a Bulldog
        // in our Vehicle Plant at (2329,1032) with every job at home priced below zero, and the path from (2061,1434)
        // ran west through the middle: it was there at 23:05, fought there and died there at 24:25 (rs245 f=41171,
        // the deep capture's `REPAIR 16412`, the only order it had)
        let com = self.def(bdef).filter(|b| b.commander).map(|b| {
            let (_, raider, ready) = self.spot_hold(g);
            (b, self.at_stake(g, eco, b), self.com_hold(), raider, ready)
        });
        let mut why: Vec<String> = Vec::new();
        let target = self
            .world
            .own
            .values()
            .filter(|o| o.id != bid && (!o.done || self.def(o.def).is_some_and(|d| d.factory)))
            .filter(|o| {
                let Some((b, stake, hold, raider, ready)) = com else {
                    return true;
                };
                let Some(od) = self.def(o.def).filter(|_| !o.done) else {
                    return false;
                };
                let left = (1.0 - o.progress).clamp(0.0, 1.0);
                let rest = self.priced(od, eco) * left;
                let busy = left * od.build_time / b.build_speed.max(f32::EPSILON);
                let (risk, way, _, reach, caught) =
                    self.com_risk(g, b, bdef, p, o.pos, busy, stake, hold, (ready, raider));
                let ok = risk < rest;
                if !ok {
                    why.push(format!(
                        "{}#{}@{:.0},{:.0} rest={rest:.0} com_risk={risk:.0} way={way:.2} stake={stake:.0} hold={hold:.2} reach={reach:.1} busy={busy:.1} caught={caught:.2}",
                        od.name, o.id, o.pos.x, o.pos.z
                    ));
                }
                ok
            })
            .min_by(|a, b| {
                (a.pos.d2(&p) + if a.done { self.map.0 } else { 0.0 })
                    .total_cmp(&(b.pos.d2(&p) + if b.done { self.map.0 } else { 0.0 }))
            })
            .map(|o| (o.id, o.done));
        if com.is_some() {
            g.log(&format!(
                "[ANV-HELP] f={} u={bid} at ({:.0},{:.0}) {} refused: {}",
                g.frame,
                p.x,
                p.z,
                target.map_or("none".to_string(), |(t, _)| format!("assist #{t}")),
                why.join("; ")
            ));
        }
        if let Some((t, done)) = target {
            if done {
                g.guard(bid, t, 0);
            } else {
                g.repair(bid, t, 0);
            }
            if let Some(o) = self.world.own.get_mut(&bid) {
                o.job = Job::Assist(t);
                o.job_frame = g.frame;
            }
        } else {
            self.found_nothing.insert(bid, g.frame);
        }
    }

    /// The spots extractor `opt` can take this frame, with what ours there extracts now (0 for a free spot): the same
    /// for every constructor and lab site, found once a frame (`cv_open`)
    fn cv_open_spots(
        &self,
        g: &Game,
        opt: i32,
        d: &Def,
        ext: &Extractors,
    ) -> std::rc::Rc<Vec<(usize, f32)>> {
        let open_spots = {
            let mut c = self.cv_open.borrow_mut();
            if c.0 != self.epoch {
                *c = (self.epoch, Default::default());
            }
            c.1.get(&opt).cloned()
        };
        open_spots.unwrap_or_else(|| {
            let t_open = TimeOnDrop::new(self, "cv.open");
            let r = ((d.xsize.max(d.zsize) * 8) as f32).max(g.extractor_radius());
            let v: Vec<(usize, f32)> = self
                .spots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| {
                    // a spot of ours whose extractor makes less is a job too, for the difference (a builder's upgrade job)
                    if self.spot_open_in(g, s, opt, ext) {
                        return Some((i, 0.0));
                    }
                    match ext
                        .ours
                        .iter()
                        .filter(|q| q.2 && q.0.d2(&s.pos) < r)
                        .find_map(|q| self.def(q.1).filter(|qd| qd.extracts < d.extracts))
                    {
                        Some(od) if !self.claims.iter().any(|c| c.1.d2(&s.pos) < r) => {
                            Some((i, od.extracts))
                        }
                        _ => None,
                    }
                })
                .collect();
            drop(t_open);
            let v = std::rc::Rc::new(v);
            self.cv_open.borrow_mut().1.insert(opt, v.clone());
            v
        })
    }

    /// The value of one constructor from this lab: the best job it would take on arrival, less its own cost.
    /// A constructor's worth from a lab at `lab`, asked once a frame per (lab, site, constructor, prices): a lab option
    /// asks it for what it makes, for what each of our labs keeps, at face and for the plan - each a walk over every
    /// spot (rs108: `lab=72068/1848` ms/calls at 12:00, 86-96% of the builders' time, 84-91 s of real time a game minute)
    fn constructor_value(&self, g: &Game, eco: &Eco, lab_def: &Def, lab: Vec3, cv: &Def) -> f32 {
        let _all = TimeOnDrop::new(self, "lab.cvall");
        // valued once an update, on the economy as the update found it, as a player assigns all their builders from one
        // look: keyed on every economy figure, each builder's pick changed them and the next builder valued every
        // constructor over every spot again (rs266 37:00 replayed: 848 builder picks a game minute, 23753 constructor
        // values over 1.17M spots, `lab=28531` ms - 0.3-0.8 s frames; BARb, acting far more often, never stalls). The
        // factory's own pick asks at face (metal at 1), a separate question
        let key = (
            lab_def.id,
            lab.x as i32,
            lab.z as i32,
            cv.id,
            u64::from(eco.p_m == 1.0),
        );
        {
            // kept for the engine's slow-update period: an order given on any frame of it acts no sooner than its end, so
            // a value worked out on its first frame is the value of every pick within it. Per frame, nothing was ever
            // reused: the builders pick one at a time, about one pick every other frame (rs266 38:00 replayed: 966 picks,
            // 26620 constructor values computed a game minute - 27 a pick)
            let mut c = self.cv_cache.borrow_mut();
            if c.0 != self.memo_period() {
                *c = (self.memo_period(), Default::default());
            }
            if let Some(&v) = c.1.get(&key) {
                return v;
            }
        }
        if !self.may_miss(LOOK) {
            return 0.0;
        }
        let t_cv = TimeOnDrop::new(self, "lab.cv");
        let v = self.constructor_value_now(g, eco, lab_def, lab, cv);
        drop(t_cv);
        if !self.miss_over.get() {
            self.cv_cache.borrow_mut().1.insert(key, v);
        }
        v
    }

    fn constructor_value_now(
        &self,
        g: &Game,
        eco: &Eco,
        lab_def: &Def,
        lab: Vec3,
        cv: &Def,
    ) -> f32 {
        let t_head = TimeOnDrop::new(self, "cv.head");
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        let (lab_bp, draw) = (lab_def.build_speed, self.lab_draw(lab_def).0);
        // the metal an extractor brings is worth what the lab turns it into, as a builder's extractor job prices it: the
        // force that metal makes in this lab's best fighter while the enemy puts the same metal into theirs (the square law
        // gives each later unit less), or the metal itself where nothing would make more of it (rs046: a Pawn valued at
        // 15x its cost by the share it moves, a Construction Bot at its extractors' bare metal - first one at 4:33)
        let fighter = lab_def
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| self.is_fighter(d))
            .map(|d| (d, d.value(ev).max(f32::EPSILON)))
            .max_by(|a, b| {
                ((self.fighter_value(a.0) - a.1) / a.1)
                    .total_cmp(&((self.fighter_value(b.0) - b.1) / b.1))
            });
        // only the metal that comes in before the armies meet can fight there: a fighter's value is the share it moves at
        // that meeting, and metal arriving after it changes no share there - it is metal, at its price. Valued as force
        // at the meeting, an extractor's yield over the whole horizon outweighed the fighters that decide it (rs054: the
        // lab made only Construction Bots 5:30-9:45, 22 by 10:00 against the winners' 7, armck 17 -> 38 as they grew)
        let meet = self.meet_secs();
        // `m` comes evenly over `span` seconds from `from` on; the part before the meeting is force, the rest is metal
        let worth = |m: f32, from: f32, span: f32| -> f32 {
            let early = if span > 0.0 {
                m * ((meet - from) / span).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let bare = m * eco.p_m;
            // none of it before the meeting: no units added, no share moved - the metal alone, without the force model
            // (rs266 37:50 replayed: every one of 83484 spot values had nothing before the meeting, the force model
            // answered 0 - or 0.004 of rounding - at 13 us a spot, `cv.line=17522` ms a game minute)
            if early <= 0.0 {
                return bare;
            }
            fighter.map_or(bare, |(f, c)| {
                bare.max(self.force_value(f, early / c, early) + (m - early) * eco.p_m)
            })
        };
        // builders free before the new one is out take the best jobs first: those standing spare (no job of ours, or
        // helping), those whose job ends within the lab's build time, and the constructors labs are making now - a new
        // constructor gets the job after theirs (rs037: 180 Construction Bots, 17-25 idle at a time; rs047: 151, as
        // builders busy for a few seconds more counted as never free and every new one was given the best job)
        let build = cv.build_time / lab_bp.max(f32::EPSILON);
        let free_by = |o: &crate::world::Own| match o.job {
            Job::None | Job::Assist(_) => true,
            Job::Build { def, .. } => self.def(def).is_some_and(|b| {
                o.spend <= 0.0 || b.cost_m / o.spend - seconds(g.frame - o.job_frame) <= build
            }),
            _ => false,
        };
        let spare = self
            .world
            .own
            .values()
            .filter(|o| o.done && free_by(o) && !self.army.has(o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && d.mobile))
            .count()
            + self
                .fac_order
                .iter()
                .filter(|&(&lab, &(_, u, _))| {
                    g.unit_order_count(lab) > 0
                        && self.def(u).is_some_and(|d| d.builder && d.mobile)
                })
                .count();
        // what the spare builders can build: a job none of them can (an Advanced Metal Extractor, for an Advanced
        // Construction Bot among Construction Bots) is the new constructor's alone, its best taken first. Ranked behind
        // every spare builder, 40 Construction Bots that can't build a Moho Mine stood before the first Advanced
        // Construction Bot, and the advanced lab stood 89% done for 15 minutes (rs228 f=48600 `lab:armalab frame=0.89
        // v=-324 made=19043 kept=19043`; owner: "mex upgrade provides 4x more income")
        let spare_defs: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| o.done && free_by(o) && !self.army.has(o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && d.mobile))
            .map(|o| o.def)
            .chain(
                self.fac_order
                    .iter()
                    .filter(|&(&lab, &(_, u, _))| {
                        g.unit_order_count(lab) > 0
                            && self.def(u).is_some_and(|d| d.builder && d.mobile)
                    })
                    .map(|(_, &(_, u, _))| u),
            )
            .collect();
        let shared = |job: i32| {
            spare_defs
                .iter()
                .any(|&sd| self.def(sd).is_some_and(|x| x.options.contains(&job)))
        };
        let mut own_best = f32::MIN;
        // the spare + 1 best jobs found so far, best first; `best` is the one the new constructor would get
        let mut top: Vec<f32> = Vec::with_capacity(spare + 2);
        let mut best = f32::MIN;
        let add = |v: f32, top: &mut Vec<f32>| -> f32 {
            let i = top.partition_point(|&x| x >= v);
            top.insert(i, v);
            top.truncate(spare + 1);
            if top.len() > spare {
                top[spare]
            } else {
                f32::MIN
            }
        };
        let straight =
            |p: Vec3| (lab.d2(&p) - cv.build_distance).max(0.0) / cv.speed.max(f32::EPSILON);
        drop(t_head);
        let t_sh = TimeOnDrop::new(self, "cv.spot_hold");
        let (whole, raider, ready) = self.spot_hold(g);
        drop(t_sh);
        // how long our constructors live in this game: their seconds at risk (the dead ones' lives and the living ones'
        // ages) over the deaths (the mean of an exponential life). A constructor gets its job's worth only if it lives
        // to finish the job, and is lost in the meantime with the rest of that chance (rs047: 151 Construction Bots,
        // 131 died to raiders in sight, each valued as if it lived the whole horizon)
        let alive_s: f32 = self
            .world
            .own
            .values()
            .filter(|o| {
                o.done
                    && self
                        .def(o.def)
                        .is_some_and(|d| d.builder && d.mobile && !d.commander)
            })
            .map(|o| seconds(g.frame - o.born))
            .sum();
        let life = if self.world.builder_dead > 0 {
            (alive_s + self.world.builder_dead_s) / self.world.builder_dead as f32
        } else {
            f32::INFINITY
        };
        let lives = |secs: f32| (-secs / life).exp();
        let want = (eco.dem_m + draw - eco.m_inc).max(0.0);
        let room = (eco.m_sto - eco.m_cur).max(0.0);
        // energy at its face, as a builder's pick records it: the metal it lets our spending use while short, else the
        // converter's rate. Not p_e: p_e is built from what our labs' orders record, and a lab that recorded a
        // constructor valued at p_e priced the next one higher (rs034: pM 1 -> 188563 in seven minutes, the lab made
        // only constructors)
        let pe = if eco.dem_e > eco.e_inc && eco.dem_e > 0.0 {
            (eco.dem_m / eco.dem_e).max(eco.e_floor)
        } else {
            eco.e_floor
        };
        // its energy jobs, valued as a builder's energy job is: built by the base, worth what it lets our spending run
        // while energy is short (rs033: the lab waited on energy with the commander the only builder, while the lab
        // weighed a constructor by extractors alone)
        for &opt in &cv.options {
            let Some(d) = self.def(opt) else { continue };
            let er = energy_rate(d, g);
            if d.mobile || er <= 0.0 || !d.weapons.is_empty() || d.factory {
                continue;
            }
            let tt = straight(self.home) + build;
            let tb = self.build_secs(eco, cv.build_speed, d);
            let left = (h - tt - tb).max(0.0);
            let short = eco.e_short(tt + tb, left);
            let useful = er.min(short);
            let v = lives(tt + tb) * (useful * pe + (er - useful) * eco.e_floor) * left
                - d.value(ev)
                - cv.value(ev) * (1.0 - lives(tt + tb));
            if shared(opt) {
                best = add(v, &mut top);
            } else {
                own_best = own_best.max(v);
            }
        }
        let t_mexl = TimeOnDrop::new(self, "cv.mexloop");
        let ext = self.extractors();
        let shared_jobs: usize = cv
            .options
            .iter()
            .filter(|&&o| shared(o))
            .filter_map(|&o| self.def(o).filter(|d| d.is_mex()).map(|d| (o, d)))
            .map(|(o, d)| self.cv_open_spots(g, o, d, &ext).len())
            .sum();
        // each spot's outcome, kept for the pick's update (`memo_period`, the inputs the walk reads): a walk cut short
        // goes on from where it stopped instead of again from its first spot, so it is counted spot by spot and cut
        // anywhere. Charged as one walk that can't be split, a retry had to be let over the frame's ceiling to get past
        // it, and spent that on new looks: 43 ms frames at 0:00 (vfy279 f=11 `spot=608`, then f=12 `look=425`)
        let kept_key = |opt: i32, si: usize| (lab_def.id, lab.x as i32, lab.z as i32, cv.id, u64::from(eco.p_m == 1.0), opt, si);
        {
            let mut c = self.cv_spot_cache.borrow_mut();
            if c.0 != self.memo_period() {
                *c = (self.memo_period(), Default::default());
            }
        }
        'opts: for &opt in &cv.options {
            let Some(d) = self.def(opt).filter(|d| d.is_mex()) else {
                continue;
            };
            let tb = self.build_secs(eco, cv.build_speed, d);
            // the new constructor is a spender too: while it builds it draws its job's metal, so the metal its extractors
            // bring is spent by it at least - capped by our spending without it, the extractor counted nothing while the
            // bank was full and the lab the only spender (rs057: no Construction Bot 3:00-8:00, banked=1665/1700, the
            // extractors 9-10 from 5:00 to 10:00 while BARb's went 9 -> 17)
            let want = want + d.cost_m / tb.max(1.0 / FPS);
            // every spot is weighed. A bound from the straight line (never longer than the path) to pass over spots that
            // cannot beat the best found cost a force value per spot, as the spot's own value does, and passed over 421 of
            // 746460 spots a game minute: it doubled the lab's cost for nothing (rs264 decide 13:00: `cv.open=746039/6380`,
            // `force_value=11397/1403477` ms, 858k of them bounds; `lab=13548` ms a game minute)
            let open_spots = self.cv_open_spots(g, opt, d, &ext);
            // the spare builders take the best shared jobs before the new constructor: while they outnumber every shared
            // job there is (those valued so far and every open spot of each extractor they share), none of these is left to it and its value can't change
            // - the walk is skipped, not cut short (rs266 38:00 replayed: `cv.line=18686/1377914` ms/spots a game
            // minute with ~40 builders spare)
            if shared(opt) && top.len() + shared_jobs <= spare {
                continue;
            }
            // the spots not yet weighed are charged as one walk (`may_take`): charged spot by spot, a walk cut halfway
            // was begun again on every retry after the plans were played again, and the commander's first pick ran 338
            // frames (vfy279 replayed: `plan=774` a frame from f=18, picked at f=429 against f=71 live)
            let left = open_spots
                .iter()
                .filter(|&&(si, _)| !self.cv_spot_cache.borrow().1.contains_key(&kept_key(opt, si)))
                .count() as i64;
            if left > 0 && !self.may_take(SPOT, left) {
                break 'opts;
            }
            for &(si, ox) in open_spots.iter() {
                // (None: passed over on its bound)
                let kept = self.cv_spot_cache.borrow().1.get(&kept_key(opt, si)).copied();
                if let Some(k) = kept {
                    if let Some(v) = k {
                        if shared(opt) {
                            best = add(v, &mut top);
                        } else {
                            own_best = own_best.max(v);
                        }
                    }
                    continue;
                }
                let s = &self.spots[si];
                // each spot at its own hold, as a builder's job reads it: what of ours reaches it before the raid has
                // killed it, not the whole army and the commander at home (rs107 2:38: `armck=5.86` over `armpw=4.31` at
                // held=0.81 - the commander's strength counted at every spot - while three Incisors chased the two
                // constructors we had off every far spot; extractors stayed at 4 from 3:00 to 5:00)
                // the same from every lab site and lab this frame: worked out once (spot_hold_cache)
                let t_hk = TimeOnDrop::new(self, "cv.hold");
                let hold_key = (s.pos.x as i32, s.pos.z as i32, d.id);
                let cached = {
                    let mut c = self.spot_hold_cache.borrow_mut();
                    if c.0 != self.memo_period() {
                        *c = (self.memo_period(), Default::default());
                    }
                    c.1.get(&hold_key).copied()
                };
                let (held, towered, back_raid, won_raid, life) = cached.unwrap_or_else(|| {
                    if !self.may_miss(LOOK) {
                        return (0.0, false, 0.0, 0.0, None);
                    }
                    let _t_miss = TimeOnDrop::new(self, "cv.hold_miss");
                    let (raid, en_raid, _) = self.raid_first(g, s.pos, ready, raider);
                    let held = self.spot_held_memo(s.pos, d, &raid, en_raid, whole, None);
                    let towered = self.tower_covers(s.pos, d);
                    let (back, won) = if towered {
                        (0.0, 0.0)
                    } else {
                        self.retake(s.pos, &raid, held)
                    };
                    let v = (held, towered, back, won, self.spot_life(g, s.pos, d));
                    if !self.miss_over.get() {
                        self.spot_hold_cache.borrow_mut().1.insert(hold_key, v);
                    }
                    v
                });
                drop(t_hk);
                // the spot's value at a travel time `tt` (seconds to the spot plus the lab's build); `bound`: without the
                // rebuild, the one term that can fall as the travel grows (a spot reached too late to be raided and built
                // again owes no rebuild) - every other term falls with the travel: less time kept, more exposed
                let value = |tt: f32, bound: bool| -> f32 {
                    // kept as a builder's extractor job is: safe until a raider can be there, our share after, and only the
                    // metal something spends (our spenders' draw beyond the income, a second lab like this one included)
                    let left = (h - tt - tb).max(0.0);
                    let safe = if towered {
                        0.0
                    } else {
                        (ready + s.pos.d2(&self.enemy_home) / raider.max(f32::EPSILON) - tt - tb)
                            .clamp(0.0, left)
                    };
                    // and won back after a raid, rebuilt, as the builder's job counts it: without it every spot a raid could
                    // reach read as lost for good to a new constructor, while the same spot was worth taking to the commander
                    // (rs159: one Construction Bot all game, at 1:16, armck missing from the lab's picks from 2:32; held=0.00 at
                    // every spot, one extractor of ours against BARb's 3-4, swing at 11:00)
                    let (back, won) = if towered {
                        (left, 0.0)
                    } else {
                        (back_raid, won_raid)
                    };
                    let again = (left - safe - back - tb).max(0.0);
                    let (spot_kept, spot_met) = Self::spot_odds(life, tb, left);
                    let kept =
                        (safe + (left - safe) * held + (1.0 - held) * won * again).min(spot_kept);
                    let rebuild = if again > 0.0 {
                        d.value(ev) * (1.0 - held) * won
                    } else {
                        0.0
                    };
                    let m = (s.metal * (d.extracts - ox) * kept).min(want * left + room);
                    // the spot's record is what happened with whatever guard we had: not discounted by the hold again (rs182)
                    let risk = cv.value(ev)
                        * ((1.0 - held)
                            * exposure(
                                ready + s.pos.d2(&self.enemy_home) / raider.max(f32::EPSILON),
                                tt + tb,
                            ))
                        .max(spot_met);
                    lives(tt + tb) * (worth(m, tt + tb, left) + energy_rate(d, g) * pe * kept)
                        - d.value(ev)
                        - if bound { 0.0 } else { rebuild }
                        - risk.max(cv.value(ev) * (1.0 - lives(tt + tb)))
                };
                // the path is no shorter than the straight line, so the value at the line's travel time bounds the spot's: a
                // spot that can't make the jobs that count (the spare builders' and the new one's, `top`, or the best of its
                // own) even then is passed over without the engine's path (rs267 live 18:00: `path@cv.mexloop=4987/66204`
                // ms/queries a game minute, `options=14663/191`, the spot loop walked ~25 times per lab decision)
                let at_least = if shared(opt) {
                    if top.len() > spare {
                        top[spare]
                    } else {
                        f32::MIN
                    }
                } else {
                    own_best
                };
                let t_line = TimeOnDrop::new(self, "cv.line");
                let passed = value(self.travel_line_secs(cv, lab, s.pos) + build, true) <= at_least;
                drop(t_line);
                if passed {
                    if !self.miss_over.get() {
                        self.cv_spot_cache.borrow_mut().1.insert(kept_key(opt, si), None);
                    }
                    continue;
                }
                let t_full = TimeOnDrop::new(self, "cv.full");
                let v = value(self.travel_secs(g, cv, lab, s.pos) + build, false);
                drop(t_full);
                if !self.miss_over.get() {
                    self.cv_spot_cache.borrow_mut().1.insert(kept_key(opt, si), Some(v));
                }
                if shared(opt) {
                    best = add(v, &mut top);
                } else {
                    own_best = own_best.max(v);
                }
            }
        }
        drop(t_mexl);
        let best = best.max(own_best);
        // and the build power it adds: income our builders and labs can't spend, fully supplied (dem_m), fills the
        // storage and is lost; a constructor spends up to its build power's draw of it - the fastest metal per
        // second among what it builds - and that metal becomes buildings at face. Builders standing spare spend it
        // first. Counted only once the storage is full by the time the constructor is out (rs067: metal banked
        // full 6:00-9:00 with one Construction Bot, armck 1.72 against armpw 2.76: its value was extractors alone)
        let over = (eco.m_inc - eco.dem_m).max(0.0);
        let spend = cv
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| !d.mobile && d.build_time > 0.0)
            .map(|d| d.cost_m * cv.build_speed / d.build_time)
            .fold(0.0, f32::max);
        // and metal standing in the store is unspent too: what the engine spends now falls short of the income plus
        // the stock spread over the time the constructor works (rs072: banked 1000-1776 from 5:00 to 14:00 with
        // over=0.0 - the builders' full demand read above income while the bank never fell - so no constructor
        // was worth its cost: armck 20.5 once at 6:52, then Pawns only, builders 4-8)
        let work = (h - build).max(f32::EPSILON);
        let drawn = g.usage(g.res_m);
        let over = over.max(eco.m_inc + eco.m_cur / work - drawn).max(0.0);
        let unspent = (over - spare as f32 * spend).max(0.0);
        let power = lives(build) * unspent.min(spend) * (h - build).max(0.0);
        // no job left for it (the builders out before it take them all, or it builds nothing: a Rector) is a job worth
        // nothing, not f32::MIN: rs168's lab line read `armrectr=-2.2e36`
        let best = if best == f32::MIN { 0.0 } else { best };
        best + power - cv.value(ev)
    }

    pub fn factories(&mut self, g: &mut Game) {
        let labs: Vec<(i32, i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter(|o| self.def(o.def).is_some_and(|d| d.factory))
            .map(|o| (o.id, o.def, o.pos))
            .collect();
        let mut idle_now: Vec<(i32, Option<i32>)> = Vec::new();
        for (lid, ldef, lpos) in labs {
            // a lab with a queue is busy; one ordered within the last slow update may not show the order yet (orders
            // reach the engine through the command stream)
            if g.unit_order_count(lid) > 0
                || self
                    .fac_order
                    .get(&lid)
                    .is_some_and(|&(f, _, _)| g.frame - f <= SLOW)
            {
                continue;
            }
            let eco = self.eco(g);
            let Some(lab) = self.def(ldef) else { continue };
            let mut picks: Vec<(f32, i32, &'static str)> = Vec::new();
            let mut faces: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
            let mut batches: std::collections::BTreeMap<i32, f32> =
                std::collections::BTreeMap::new();
            // the metal the lab turns into fighters by the time a raid of theirs can cross, and over the horizon: as fast
            // as its quickest kind turns metal into units, as far as the metal held and coming in pays. Every kind is
            // weighed at the same metal: on the square law's flattening curve a smaller batch always shows the better
            // return per metal, so the cheap kind won whatever it was worth metal for metal (rs092: Rover n=5 for 185
            // metal 19.97 against Blitz n=3 for 378 16.38, with one Incisor seen - force per metal 1.41 against 1.97 -
            // and the Rovers lost an extractor, a Rover and most of a Construction Vehicle to it)
            let meet = self.meet_secs();
            let rate = lab
                .options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| d.mobile && self.is_fighter(d) && d.build_time > 0.0)
                .map(|d| d.cost_m / d.build_time)
                .fold(0.0, f32::max);
            let metal = |t: f32| (lab.build_speed * t * rate).min(eco.m_cur + eco.m_inc * t);
            let (m_first, m_last) = (metal(meet), metal(self.h.max(meet)));
            // a scout, as a player makes one: a look at their base is due and this lab makes a unit that gets there for
            // less metal tied up (its value x its build and travel time) than any member - the cheapest look, not the
            // cheapest unit. Worth the look's value beyond its cost (#133: 1v1 winners make a Rover or a Tick by ~2.8 min,
            // 312 Rovers and 180 Ticks before 6:00 in 107 games, runs/replays.db `built`; rs100 sent Pawns, the one that
            // reached their base dead at (6983,1287) having seen 50 metal)
            let look = if self.army.scout.is_none() {
                self.look_value()
            } else {
                0.0
            };
            let member_look = self.member_look_cost();
            let mut scout_note = String::new();
            if let Some((sv, so, sc)) = lab
                .options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| d.mobile && !d.builder && d.speed > 0.0 && d.los > 0.0)
                .map(|d| {
                    let c = d.value(self.defs.e_per_m).max(f32::EPSILON);
                    (
                        c * (d.build_time / lab.build_speed.max(f32::EPSILON)
                            + lpos.d2(&self.enemy_home) / d.speed),
                        d.id,
                        c,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
            {
                scout_note = format!(
                    " scout={}:{sv:.0}/{member_look:.0} look={look:.0}",
                    self.def(so).map_or("?", |d| d.name.as_str())
                );
                if look > sc && sv < member_look {
                    picks.push(((look - sc) / sc, so, "scout"));
                }
            }
            for &o in &lab.options {
                let Some(d) = self.def(o) else { continue };
                if !d.mobile {
                    continue;
                }
                let cost = d.value(self.defs.e_per_m).max(f32::EPSILON);
                if d.builder && !d.is_armed() {
                    // at face, metal at 1: the metal its extractors bring is worth what it is turned into, and so is the
                    // metal it costs - scarce metal raises both alike, so the price cancels from its return on its
                    // cost (a fighter's share is no price at all). Priced at pM it won while metal was short, which is
                    // exactly when a raid is on (rs050: armck v=144 face=15.7 pM=13.3 against armpw=9.7, army 0 vs 606
                    // at 5:00); recorded at pM it fed pM (rs048/rs049: pM 1 -> 18 -> 86, armck=569 against armpw=33)
                    let face = Eco {
                        p_m: 1.0,
                        ..eco.clone()
                    };
                    let v = self.constructor_value(g, &face, lab, lpos, d) / cost;
                    faces.insert(o, v);
                    picks.push((v, o, "constructor"));
                } else if self.is_fighter(d) {
                    // the enemy puts the same metal into its own mix meanwhile: the fighter is worth what it moves
                    // beyond that (a constructor's income is weighed against the enemy's the same way)
                    // and a lab that turns to fighters makes a batch by the time a raid of theirs can cross: what its
                    // build power makes of them in that time, as far as the metal held and coming in pays. One unit at a
                    // time against their whole force is worth next to nothing (the square law: the share grows with the
                    // square of a small army), so the lab made constructors until the enemy was in our base (rs081,
                    // rs082: three Construction Bots 1:52-2:22, Pawn 0.27-0.64 against 1.9-4.7, army 0 at 3:00 against
                    // BARb's 266, 54 at 4:00 against 506)
                    // ...and not only the batch of one crossing: the square law is convex while our army is small, so
                    // the first batch moves the share by next to nothing however many follow it. With BARb's army 9x ours
                    // (4200 against 450 at 10:00) every fighter read -17 against a constructor's 1.9 and the lab made 36
                    // constructors to 9 fighters while our income was twice theirs (rs087, 44.7 against 20.4) until we
                    // lost at 14:45. A player weighs the army the lab can make: the batch is the one with the best return
                    // per unit, from one crossing's batch up to what the lab makes over the horizon, doubling
                    // ...and as far as the energy free for building pays for them: a kind that costs more energy than
                    // comes in by then is made in a smaller batch (rs093: four Blitz, 900 energy each, on ~25 energy a
                    // second; the plant made two by 2:09 and stalled the base on energy from 1:31 to the stop at 4:00 -
                    // the commander's wind turbine stood unfinished 81 s, no extractor 1:08-4:07)
                    // - and only the energy the other spenders leave: the other labs and our builders draw the same income
                    // (rs202 5:00-9:59: two labs each read the whole 84/s as free and drew 110/s apiece, `[ANV-SIM] f=9000
                    // flows=0.0:9.64:110.71:inf;...;0.0:9.64:110.71:inf missE=146`; energy at 0 for five minutes, a Mace
                    // took 78 s and the Advanced Solar 4.5 min). This lab's own draw, if its last order is still counted
                    // in the building draw, is not another's
                    let own_e = self
                        .fac_order
                        .get(&lid)
                        .and_then(|&(_, u, _)| self.def(u))
                        .filter(|u| u.build_time > 0.0)
                        .map_or(0.0, |u| lab.build_speed * u.cost_e / u.build_time);
                    let others_e = (eco.e_build - own_e).max(0.0);
                    let e_free =
                        |t: f32| eco.e_cur + (eco.e_inc - eco.e_upkeep - others_e).max(0.0) * t;
                    let by_e = |t: f32| {
                        if d.cost_e > 0.0 {
                            e_free(t) / d.cost_e
                        } else {
                            f32::MAX
                        }
                    };
                    let batch =
                        |m: f32, t: f32| (m / d.cost_m.max(f32::EPSILON)).min(by_e(t)).max(1.0);
                    let (first, last) = (batch(m_first, meet), batch(m_last, self.h.max(meet)));
                    let mut n = first;
                    let mut best = f32::MIN;
                    let mut best_n = n;
                    loop {
                        let r = (self.force_value(d, n, n * cost) - n * cost) / (n * cost);
                        if r > best {
                            best = r;
                            best_n = n;
                        }
                        if n >= last {
                            break;
                        }
                        n = (n * 2.0).min(last);
                    }
                    batches.insert(o, best_n);
                    picks.push((best, o, "fighter"));
                }
            }
            picks.sort_by(|a, b| b.0.total_cmp(&a.0));
            // each pick with its inputs: a fighter's share of its life it can fire on the mix seen (r), its dps on that
            // mix, hp and cost (rs066: Pawns first all game and the line could not show whether the reach acted)
            let them = self.enemy_mix();
            // every pick: a constructor below the fourth fighter showed nowhere (rs160 2:32-5:57: armck absent from every
            // line), and the Centurion the Hooked winner on our start made first (1415ee.. 1:26, 1:36) never showed in rs258
            let line: Vec<String> = picks
                .iter()
                .map(|p| {
                    let Some(d) = self.def(p.1) else {
                        return format!("?={:.3}", p.0);
                    };
                    if p.2 != "fighter" || them.is_empty() {
                        return format!("{}={:.3}", d.name, p.0);
                    }
                    let n: f32 = them.iter().map(|t| t.1).sum::<f32>().max(f32::EPSILON);
                    let r: f32 = them
                        .iter()
                        .filter_map(|&(t, k)| self.def(t).map(|td| self.in_reach(d, td) * k))
                        .sum::<f32>()
                        / n;
                    // the value's two parts for the batch: the fight with their army as it answers, and the raid on our side
                    let k = batches.get(&p.1).copied().unwrap_or(1.0);
                    let c = d.value(self.defs.e_per_m);
                    let rv = self.raid_value(d, k);
                    let fv = self.force_value(d, k, k * c) - rv;
                    format!(
                        "{}={:.3}(n={k:.0} r={r:.2} dps={:.0} hp={:.0} c={c:.0} fight={fv:.0} raid={rv:.0})",
                        d.name,
                        p.0,
                        self.dps_vs(d, &them),
                        d.health,
                    )
                })
                .collect();
            // a unit worth less than its cost is not made: the metal kept is worth itself, and the lab looks again next
            // update (rs051: armpw v=-0.371 made at f=8070, the best of four losing picks)
            // the lab's best fighter against the raiders on our side, whichever it picks (rs054: raid=0 on every
            // constructor line hid what a Pawn was worth while two Grunts were in)
            let raid = lab
                .options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| self.is_fighter(d))
                .map(|d| self.raid_value(d, 1.0))
                .fold(0.0, f32::max);
            // a lab left idle says why, once when it stops and again when its best pick changes (rs259: the Advanced
            // Vehicle Plant done at 22:25 made one Bull, one Luger and one Advanced Construction Vehicle in 30 minutes, and
            // no line said why)
            let best = picks.first().map_or(-1, |p| p.1);
            if picks.first().is_none_or(|p| p.0 <= 0.0) {
                if self.fac_idle.get(&lid) != Some(&best) {
                    g.log(&format!(
                        "[ANV-FAC] f={} idle {} #{lid} pM={:.2} m={:.0}+{:.1}/s e={:.0}+{:.1}/s build_e={:.0} | {}{}",
                        g.frame,
                        lab.name,
                        eco.p_m,
                        eco.m_cur,
                        eco.m_inc,
                        eco.e_cur,
                        eco.e_inc,
                        eco.e_build,
                        line.join(" "),
                        scout_note
                    ));
                }
                idle_now.push((lid, Some(best)));
            } else {
                idle_now.push((lid, None));
            }
            if let Some(&(v, def, what)) = picks.first().filter(|p| p.0 > 0.0) {
                g.produce(lid, def, 0);
                self.fac_order.insert(
                    lid,
                    (
                        g.frame,
                        def,
                        faces.get(&def).copied().unwrap_or(v).max(0.0) + 1.0,
                    ),
                );
                g.log(&format!(
                    "[ANV-FAC] f={} execute {} {} v={:.3} face={:.3} pM={:.2} useM={:.2} over={:.1} room={:.0} raid={:.0} meet={:.0} lives={} dead={} held={:.2} en={:.0} {} | {}{}",
                    g.frame, self.def(def).map(|d| d.name.as_str()).unwrap_or("?"), what, v, faces.get(&def).copied().unwrap_or(v), eco.p_m, eco.use_m,
                    (eco.m_inc - eco.dem_m).max(0.0), (eco.m_sto - eco.m_cur).max(0.0),
                    raid, self.meet_secs(),
                    self.world.own.values().filter(|o| o.done && self.def(o.def).is_some_and(|d| d.builder && d.mobile && !d.commander)).count(), self.world.builder_dead, self.spot_hold(g).0, self.enemy_force().strength(), self.prior_note.borrow(), line.join(" "), scout_note
                ));
            }
        }
        for (lid, b) in idle_now {
            match b {
                Some(b) => self.fac_idle.insert(lid, b),
                None => self.fac_idle.remove(&lid),
            };
        }
    }
}

/// Half the diagonal of the ground a unit stands on: `xsize` by `zsize` squares of 8 elmos (engine: SQUARE_SIZE)
pub fn footprint_half(d: &Def) -> f32 {
    4.0 * ((d.xsize * d.xsize + d.zsize * d.zsize) as f32).sqrt()
}

/// The distance from `p` to the segment `a`-`b` on the ground plane
pub fn seg_d(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    path_near(&[a, b], p).0
}

/// The least distance from `p` to the path through `pts` (on the ground plane), and the path's longest step
pub fn path_near(pts: &[Vec3], p: Vec3) -> (f32, f32) {
    let mut best = pts.first().map_or(f32::MAX, |a| a.d2(&p));
    let mut step = 0.0f32;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let len2 = dx * dx + dz * dz;
        step = step.max(len2.sqrt());
        let t = if len2 > 0.0 {
            (((p.x - a.x) * dx + (p.z - a.z) * dz) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (cx, cz) = (a.x + t * dx - p.x, a.z + t * dz - p.z);
        best = best.min((cx * cx + cz * cz).sqrt());
    }
    (best, step)
}

pub fn seconds(frames: i32) -> f32 {
    frames as f32 / FPS
}

/// Adds the time from its making to its drop to a part of the job search (each option's turn of the loop, whatever
/// `continue` ends it)
pub(super) struct TimeOnDrop<'a>(
    pub &'a super::Brain,
    pub &'static str,
    pub std::time::Instant,
    /// the engine's calls and time when it began (`tape::engine_so_far`)
    pub (u64, u64),
    /// the part it was entered from (`tape::scope_enter`)
    pub &'static str,
);

impl<'a> TimeOnDrop<'a> {
    /// Times `name` until dropped; while it runs, the engine queries asked are counted under it too (`asked`).
    pub fn new(b: &'a super::Brain, name: &'static str) -> Self {
        b.scope.borrow_mut().push(name);
        let prev = crate::tape::scope_enter(name);
        TimeOnDrop(b, name, std::time::Instant::now(), crate::tape::engine_so_far(), prev)
    }
}

impl Drop for TimeOnDrop<'_> {
    fn drop(&mut self) {
        {
            let mut s = self.0.scope.borrow_mut();
            if let Some(i) = s.iter().rposition(|&n| n == self.1) {
                s.remove(i);
            }
        }
        crate::tape::scope_leave(self.4);
        let mut m = self.0.job_ms.borrow_mut();
        let e = m.entry(self.1).or_insert((0.0, 0));
        e.0 += self.2.elapsed().as_secs_f64() * 1000.0;
        e.1 += 1;
        drop(m);
        // what it asked of the engine, its inner parts with it (`eng@name=ms/calls` on the jobs line): rs274's
        // `tower.setup` took 76-202 ms a call live and 0-1 ms replayed on a tape that answered free, and no line said
        // which of its engine calls held the rest
        let (n, ns) = crate::tape::engine_so_far();
        if n > self.3 .0 {
            let mut a = self.0.asked_by.borrow_mut();
            let e = a.entry(("eng", self.1)).or_insert((0.0, 0));
            e.0 += (ns - self.3 .1) as f64 / 1e6;
            e.1 += (n - self.3 .0) as u32;
        }
    }
}

/// The same units with one entry per kind, the weights summed (`force_of` and `dps_vs` are sums over weighted kinds).
/// The way a raid comes to one of our buildings (`Brain::raid_ways`): where it stands to fire, the stretch of its path
/// walked up to that, and the box around both
pub struct RaidWay {
    pub id: i32,
    /// the metal of the spot it stands on (an extractor's; none for the rest)
    pub spot: f32,
    pub stand: Vec3,
    pub walk: Vec<Vec3>,
    pub lo: (f32, f32),
    pub hi: (f32, f32),
}

impl RaidWay {
    /// A tower at `at` reaching `range` stands in the raid's way to this building: its stand, or the walk up to it, is
    /// in reach
    pub fn behind(&self, at: Vec3, range: f32) -> bool {
        // the box first: nothing in it is nearer than the box. One elmo more than the reach guards the box's rounding;
        // the points themselves are tested exactly
        let dx = (self.lo.0 - at.x).max(at.x - self.hi.0).max(0.0);
        let dz = (self.lo.1 - at.z).max(at.z - self.hi.1).max(0.0);
        if (dx * dx + dz * dz).sqrt() > range + 1.0 {
            return false;
        }
        self.stand.d2(&at) <= range || self.walk.iter().any(|x| x.d2(&at) <= range)
    }
}

/// The extractors standing or framed (`Brain::extractors`): ours as (where, kind, finished), theirs by where
pub struct Extractors {
    pub ours: Vec<(Vec3, i32, bool)>,
    pub theirs: Vec<Vec3>,
}

pub(crate) fn merge_kinds(u: &[(i32, f32)]) -> Vec<(i32, f32)> {
    let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
    for &(k, w) in u {
        *m.entry(k).or_default() += w;
    }
    m.into_iter().collect()
}
