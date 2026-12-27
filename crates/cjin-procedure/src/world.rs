//! The interfaces the procedure works over.
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_repo::Repository;
use cjin_rows::RowSource;
use cjin_runner::{RunError, Runner};
use cjin_store::Store;
use cjin_ting::Ting;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

pub trait Runners: Sync {
    fn versions(&self, runner: &RunnerConfig, root: &str) -> Option<Vec<(String, String)>> {
        self.runner(&runner.kind).tool_versions(runner, Path::new(root))
    }
    fn runner(&self, kind: &str) -> &dyn Runner;
    fn prebuild(&self, _roots: &[String]) {}
    fn prepare(&self, _cases: &[(TestCase, Vec<String>)], _jobs: usize) -> Result<BTreeSet<String>, RunError> {
        Ok(BTreeSet::new())
    }
    fn finish(&self) {}
    fn notes(&self) -> Vec<String> {
        Vec::new()
    }
}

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
