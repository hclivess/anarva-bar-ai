//! Layer 3, the builder's jobs: `Brain::jobs` lists what a builder can do, one kind at a time through `JOB_KINDS`,
//! then prices and orders the list (docs/wiki/architecture.md). A kind is one function over the option it is given;
//! it is taken out or added by its line here.

pub(crate) mod antinuke;
mod converter;
mod energy;
mod jammer;
mod lab;
mod mex;
pub(crate) mod nano;
mod pulse;
mod radar;
mod storage;
mod tower;

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick};
use crate::defs::Def;
use crate::game::Game;
use crate::world::Own;

/// What a kind does after it has weighed an option
pub(crate) enum Then {
    /// the next kind weighs the same option
    NextKind,
    /// the option is done with: the next option
    NextOption,
}

/// One kind of job: weighs option `opt` (def `d`) for the builder in `cx`, adds what it finds to `cx`
pub(crate) type JobKind = fn(&Brain, &Game, &Eco, &mut JobCtx<'_>, i32, &Def) -> Then;

/// The kinds, in the order each option is weighed by them
pub(crate) const JOB_KINDS: [(&str, JobKind); 11] = [
    ("mex", Brain::job_mex),
    ("tower", Brain::job_tower),
    ("pulse", Brain::job_pulse),
    ("antinuke", Brain::job_antinuke),
    ("jammer", Brain::job_jammer),
    ("radar", Brain::job_radar),
    ("conv", Brain::job_conv),
    ("store", Brain::job_store),
    ("energy", Brain::job_energy),
    ("nano", Brain::job_nano),
    ("lab", Brain::job_lab),
];

/// What the kinds share while one builder's options are weighed: the builder, the horizon, the hold of the spots, and
/// what the kinds have found so far
pub(crate) struct JobCtx<'a> {
    pub bid: i32,
    pub o: &'a Own,
    /// the builder's def
    pub b: &'a Def,
    /// the planning horizon (s)
    pub h: f32,
    /// energy a metal is worth
    pub ev: f32,
    /// the share of the spots held, the raider and when it is ready (`spot_hold`)
    pub held: f32,
    pub raider: f32,
    pub ready: f32,
    /// the jobs found
    pub out: Vec<Pick>,
    /// extractor picks as (index in out, metal they keep over the horizon, the rest of their value): their metal is
    /// priced once the labs say what it turns into
    pub mexes: Vec<(usize, f32, f32, f32, f32)>,
    pub towers: Vec<usize>,
    /// the draw of the best lab worth building: metal it will spend once it stands
    pub planned: f32,
    /// and the planned lab's energy draw with it (dm, de)
    pub planned_e: (f32, f32),
    /// what a metal of flow turns into in the best lab that is held back by metal (a player's next use for it)
    pub lab_rate: f32,
}
