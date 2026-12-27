mod bootstrap;
mod python_env;
mod session_rows;
use self::{bootstrap::bootstrap, python_env::python_env, session_rows::session_rows};
mod collected;
mod collected_listing;
mod listing_reads;
mod listing_failed;
#[cfg(test)]
mod listing_failed_tests;
mod failed;
mod nodes;
mod notes;
mod collection;
#[cfg(test)]
mod collection_tests;
mod holding_root;
#[cfg(test)]
mod holding_root_tests;
mod uncollected_fault;
#[cfg(test)]
mod uncollected_fault_tests;
use self::{holding_root::holding_root, uncollected_fault::uncollected_fault};
use cjin_cases::{normal_path, RunnerConfig, TestCase, TestKind};
use read_regular::{look, PathKind};
use std::path::Path;
use cjin_execution::{begin, execute, Command, Execution};
mod learned_versions;
mod learn_versions;
mod pytest_versions;
mod runner_root;
mod node_selection;
mod run_kind;
mod scans;
mod script_file;
#[cfg(test)]
mod script_file_tests;
mod stored_file;
#[cfg(test)]
mod stored_file_tests;
mod results;
mod trace;
mod packages;
mod pytest;
mod pytest_bridge;
pub use self::{packages::packages, pytest::Pytest};
pub use pytest_bridge::Pytest;
use cjin_rows::session;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
pub const SCAN_WRITER: &str = include_str!("writer.py");

impl Runner for Pytest<'_> {
    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.learned_versions(runner, &normal_path(&root.to_string_lossy()))
    }

    fn root_of(&self, runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        matches!(case.kind, TestKind::Pytest { .. }).then(|| cjin_runner::root_key(&self.runner_root(runner, &case.file())))
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let (discovery, uncollected) = self.list_collected(runner, root)?;
        uncollected_fault(root, discovery, uncollected)
    }

    fn list_naming_unreadable(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        let (discovery, uncollected) = self.list_collected(runner, root)?;
        let top = self.ctx.evaluator.top();
        if uncollected.iter().all(|file| {
            matches!(look(&top.join(&file.path)), PathKind::Regular { readable: false } | PathKind::Unreadable)
        }) {
            return Ok((discovery, uncollected));
        }
        uncollected_fault(root, discovery, uncollected).map(|found| (found, Vec::new()))
    }

    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        self.collected_listing(runner, root)
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        Ok(stored_file::stored_file(case))
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let case = cases.first().ok_or_else(|| "empty pytest selection".to_string())?;
        let runner = self.ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let nodes = cases.iter().map(|c| match &c.kind {
            TestKind::Pytest { node } if c.runner == case.runner && c.file() == case.file() => Ok(node.clone()),
            _ => Err(format!("{} is outside the selected pytest file", c.id)),
        }).collect::<Result<Vec<_>, _>>()?;
        self.trace(runner, cases, nodes)
    }

    fn chain(&self, _case: &TestCase) -> Chain {
        Chain::NoChain
    }
}
