mod collected;
mod failed;
mod nodes;
mod collection;
#[cfg(test)]
mod collection_tests;
mod holding_root;
#[cfg(test)]
mod holding_root_tests;
mod listing;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
mod node_selection;
mod scans;
mod stored_file;
#[cfg(test)]
mod stored_file_tests;
mod results;
mod trace;
mod packages;
pub use packages::packages;
mod pytest;
mod pytest_bridge;
pub use pytest::Pytest;
pub use pytest_bridge::Pytest;
use cjin_rows::session;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
pub const SCAN_WRITER: &str = include_str!("writer.py");

impl Runner for Pytest<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let (discovery, uncollected) = self.list_collected(runner, root)?;
        if uncollected.is_empty() {
            return Ok(discovery);
        }
        let message = uncollected.into_iter().map(|file| {
            format!("Listing {root}: pytest could not collect {}:\n{}", file.path, file.output)
        }).collect::<Vec<_>>().join("\n");
        Err(ListingError::Pending { message, tracer_fault: false, tests: discovery.tests })
    }

    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        self.listing(runner, root)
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
}
fn python_env(ctx: &Execution<'_>) -> Vec<(String, String)> {
    vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("PYTHONPYCACHEPREFIX".into(), ctx.state.join("pycache").to_string_lossy().into_owned()),
    ]
}
fn bootstrap(ctx: &Execution<'_>) -> String {
    let names: Vec<_> = ctx.config.caller_env.iter()
        .filter(|name| session::lookup(name)).collect();
    let names = serde_json::to_string(&names).unwrap();
    format!("{}\nsession_reads = observe_session({names})", include_str!("environment.py"))
}
fn session_rows(ctx: &Execution<'_>, data: &str, rows: &mut Vec<cjin_rows::Row>) -> Result<(), String> {
    let names: Vec<String> = serde_json::from_str(data).map_err(|_| "invalid pytest environment reads")?;
    for name in names {
        if session::lookup(&name) && !name.contains(['=', '\0']) {
            rows.push(ctx.evaluator.now(session::READ, &name));
        }
    }
    Ok(())
}
