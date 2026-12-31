//! Layer 3, the builder's jobs: `Brain::jobs` lists what a builder can do, one kind at a time through `JOB_KINDS`,
//! then prices and orders the list (docs/wiki/architecture.md). A kind is one function over the option it is given;
//! it is taken out or added by its line here.

pub(crate) mod antinuke;
pub(crate) mod cannon;
mod converter;
pub(crate) mod energy;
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
pub(crate) const JOB_KINDS: [(&str, JobKind); 12] = [
    ("mex", Brain::job_mex),
    ("cannon", Brain::job_cannon),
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
    /// priced once the labs say what it turns into. The last is the seconds it brings it, infinite for one built over an
    /// ally's: what we can still spend is no bound on the ally's metal
    pub mexes: Vec<(usize, f32, f32, f32, f32)>,
    pub towers: Vec<usize>,
    /// the draw of the best lab worth building: metal it will spend once it stands
    pub planned: f32,
    /// and the planned lab's energy draw with it (dm, de)
    pub planned_e: (f32, f32),
    /// what a metal of flow turns into in the best lab that is held back by metal (a player's next use for it)
    pub lab_rate: f32,
}

#[cfg(test)]
mod tests {
    /// The job functions of a kind's file: `fn job_*` that answer `Then` and take the option, without the helpers a kind
    /// calls itself (private, `job_tower_air`)
    fn kinds(src: &str) -> Vec<String> {
        src.lines()
            .filter_map(|l| l.trim().strip_prefix("pub(crate) fn "))
            .filter(|l| l.starts_with("job_") && l.contains("-> Then"))
            .filter_map(|l| l.split('(').next().map(str::to_string))
            .collect()
    }

    /// What of a kind's file the list lacks: its `mod` line, a job of its own, or a job's line in `JOB_KINDS`
    fn lacks(list: &str, file: &str, src: &str) -> Vec<String> {
        let mut out = Vec::new();
        let declared = |l: &str| {
            let l = l.trim();
            l == format!("mod {file};") || l == format!("pub(crate) mod {file};")
        };
        if !list.lines().any(declared) {
            out.push(format!("{file}.rs is no module: `mod {file};` is missing"));
        }
        let table = list.split("JOB_KINDS: [").nth(1).and_then(|t| t.split("];").next()).unwrap_or("");
        let calls: Vec<&str> = table.lines().map(str::trim).filter(|l| !l.starts_with("//")).collect();
        let jobs = kinds(src);
        if jobs.is_empty() {
            out.push(format!("{file}.rs has no `pub(crate) fn job_*` answering `Then`"));
        }
        for j in jobs {
            if !calls.iter().any(|l| l.contains(&format!("Brain::{j})"))) {
                out.push(format!("{file}.rs: `{j}` is not in JOB_KINDS"));
            }
        }
        out
    }

    /// Every file here is a kind the job list weighs. eb31df2 (2026-12-19), core-rs set back to a9abba0, took the
    /// anti-nuke's two lines out of this file and left `antinuke.rs` where it was: it compiled into nothing, no warning
    /// named it, and no anti-nuke was built since (owner: Anarva never builds one)
    #[test]
    fn every_kind_in_the_folder_is_weighed() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/brain/jobs");
        let read = |p: &std::path::Path| std::fs::read_to_string(p).expect("a source file");
        // the list without this test, whose own text names what it looks for
        let own = read(&std::path::Path::new(dir).join("mod.rs"));
        let list = own.split("#[cfg(test)]").next().expect("the list");
        let mut files = 0;
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).expect("the jobs folder") {
            let p = e.expect("an entry").path();
            let file = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            if p.extension().is_some_and(|x| x == "rs") && file != "mod" {
                files += 1;
                out.extend(lacks(list, &file, &read(&p)));
            }
        }
        assert!(files > 0, "no kind found in {dir}");
        assert!(out.is_empty(), "{out:#?}");
        // and the list itself is walked for each option
        assert!(read(&std::path::Path::new(dir).join("../econ.rs")).contains("in JOB_KINDS {"));
    }

    /// The check itself: a kind declared and listed passes; one undeclared, unlisted or listed only in a comment does not
    #[test]
    fn a_kind_left_out_is_named() {
        let src = "    pub(crate) fn job_a(&self, opt: i32) -> Then {\r\n    fn job_a_air(&self) -> Then {";
        let list = |m: &str, k: &str| format!("{m}\r\nconst JOB_KINDS: [(&str, JobKind); 1] = [\r\n    {k}\r\n];");
        let line = "(\"a\", Brain::job_a),";
        assert!(lacks(&list("mod a;", line), "a", src).is_empty());
        assert_eq!(lacks(&list("", line), "a", src).len(), 1);
        assert_eq!(lacks(&list("mod a;", ""), "a", src).len(), 1);
        assert_eq!(lacks(&list("mod a;", &format!("// {line}")), "a", src).len(), 1);
        assert_eq!(lacks(&list("// mod a;", ""), "a", src).len(), 2);
    }
}
