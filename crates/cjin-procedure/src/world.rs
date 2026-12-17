//! The interfaces the procedure works over.
use cjin_cases::{JinConfig, TestCase};
use cjin_repo::Repository;
use cjin_rows::RowSource;
use cjin_runner::Runner;
use cjin_store::Store;
use cjin_ting::Ting;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

/// The runners of one invocation, by kind, and the preparation a selection needs before it runs.
pub trait Runners: Sync {
    /// The runner of `kind` (`cargo`, `pytest`).
    fn runner(&self, kind: &str) -> &dyn Runner;
    /// Builds what listing `roots` needs, before any is listed.
    fn prebuild(&self, _roots: &[String]) {}
    /// Prepares `cases` to run with `jobs` test files at once (ruling 50: the build is told too); returns the ids of
    /// those that need the workers to themselves.
    fn prepare(&self, _cases: &[(TestCase, Vec<String>)], _jobs: usize) -> Result<BTreeSet<String>, String> {
        Ok(BTreeSet::new())
    }
    /// Releases what the runs held.
    fn finish(&self) {}
    /// What the runners have to say once about this run (ruling 59: tests run untraced; ruling 60: a build's cost).
    fn notes(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Everything one proof reads and writes through: the worktree's top, `jin.toml`, the store, Ting, the repository,
/// the runners, the rows' current state, this platform; `ready`, asked before each launch whether the time that run
/// needs is left (always yes unless the caller bounds the call, ruling 49); `fits`, the same question asked before
/// preparing or building, which launches nothing; and `say`, which prints a line at once, before the report (the
/// size of a proof, ruling 48).
pub struct World<'a> {
    pub top: &'a Path,
    pub config: &'a JinConfig,
    pub store: &'a (dyn Store + Sync),
    pub ting: &'a dyn Ting,
    pub repo: &'a dyn Repository,
    pub runners: &'a dyn Runners,
    pub rows: &'a (dyn RowSource + Sync),
    pub platform: &'a str,
    pub ready: &'a (dyn Fn(Duration) -> bool + Sync),
    pub fits: &'a (dyn Fn(Duration) -> bool + Sync),
    pub say: &'a (dyn Fn(&str) + Sync),
}
