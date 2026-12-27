mod bootstrap;
mod python_env;
mod session_rows;
use self::{bootstrap::bootstrap, python_env::python_env, session_rows::session_rows};
mod collected;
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
use self::{collection::collection, failed::Failed, holding_root::holding_root, listing_failed::listing_failed};
use cjin_cases::{normal_path, RunnerConfig, TestCase, TestKind};
use std::{ffi::OsStr, path::Path};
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
use cjin_rows::{session, DECL};
use cjin_runner::{stopped_fault, Chain, Discovery, ListingError, MetFault, RunError, RunFault, Runner, StopKind, TestRun, Uncollected};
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
        if uncollected.is_empty() {
            return Ok(discovery);
        }
        let message = uncollected.into_iter().map(|file| {
            format!("Listing {root}: pytest could not collect {}:\n{}", file.path, file.output)
        }).collect::<Vec<_>>().join("\n");
        Err(ListingError::Pending { message, stop: None, tracer_fault: false, tests: discovery.tests, fault: None })
    }

    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        let ctx = &self.ctx;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let boundary = serde_json::Value::from(self.runner_root(runner, root));
        let script = format!("{}\nrunner_root = {boundary}\n{}", bootstrap(ctx), include_str!("collect.py"));
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = ctx.state.join(format!("listing-{}-{n}.script", std::process::id()));
        std::fs::create_dir_all(ctx.state).and_then(|_| script_file::script_file(&path, &script))
            .map_err(|e| format!("4:cannot prepare pytest listing: {e}"))?;
        let target = if root.is_empty() { "." } else { root };
        let args = [path.display().to_string(), "--collect-only".into(), "--rootdir=.".into(),
            "-q".into(), "-p".into(), "no:cacheprovider".into(), target.into()];
        let env = python_env(ctx);
        let carried: Vec<_> = ctx.config.caller_env.iter()
            .map(|key| ctx.evaluator.now(cjin_rows::ENV, key)).collect();
        let (limit, bounded) = cjin_runner::build_limit();
        let mut run = ctx.tracer.trace(OsStr::new(&python), &args, ctx.evaluator.top(),
            &session::inherited(&ctx.config.caller_env, true), &env, limit, ctx.tools);
        let _ = std::fs::remove_file(path);
        if run.refused {
            let kind = cjin_runner::launch_refused().unwrap_or(StopKind::Refused);
            return Err(stopped_fault(kind, &format!("Listing {root}")).into());
        }
        if cjin_runner::stop_requested() {
            let kind = cjin_runner::run_ended_by(bounded).unwrap_or(StopKind::Ended);
            return Err(stopped_fault(kind, &format!("Listing {root}")).into());
        }
        if run.over_limit && bounded {
            return Err(stopped_fault(StopKind::Bound, &format!("Listing {root}")).into());
        }
        let command = format!("{python} --collect-only {target}");
        if let Some(start) = run.fault.as_ref().filter(|start| cjin_runner::deadline().is_some_and(|end| start.met >= end)) {
            let message = cjin_runner::cut_text(&format!("Listing {root}"));
            let fault = Some(MetFault::new(&python, &command, &start.cause, &start.reason, start.met));
            return Err(ListingError::Pending { message, stop: Some(StopKind::Bound), tracer_fault: false, tests: Vec::new(), fault });
        }
        if !run.over_limit && run.fault.is_none() && run.seen.is_some_and(|seen| cjin_runner::past_bound(seen, cjin_runner::deadline())) {
            return Err(RunFault::Stopped(StopKind::Bound, cjin_runner::cut_text(&format!("Listing {root}"))).into());
        }
        if run.not_installed {
            return Err(ListingError::Fatal(cjin_runner::tool_fault_lines(&python, &command, "not installed", "tool-missing")));
        }
        let (nodes, reports) = match collection(&run.output, run.code) {
            Ok(found) => (found.nodes, Ok(found.uncollected)),
            Err(error) => (nodes::nodes(&run.output), Err(error)),
        };
        let tests: Vec<_> = nodes.into_iter().map(|node| format!("{}:{node}", runner.name)).collect();
        let pending = |message| ListingError::Pending { message, stop: None, tracer_fault: false, tests: tests.clone(), fault: None };
        let mut rows = Vec::new();
        ctx.register_utilities(&mut run, &mut rows);
        let met = cjin_execution::take_protected(&mut run.unseen);
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(met);
        if !run.unseen.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while listing {root}.", run.unseen.join(", ")
            ));
        }
        let uncollected = reports.map_err(|error| {
            let message = match error {
                Failed::Exit => listing_failed(root, run.code, &run.why, &run.output),
                Failed::Incomplete => format!("incomplete pytest listing for {root}."),
            };
            pending(message)
        })?;
        let read = ctx.read_rows(&run);
        rows.extend(listing_reads::listing_reads(read, &|file| ctx.evaluator.now(cjin_rows::WT, file)));
        rows.extend(ctx.evaluator.list_rows(root));
        for data in run.output.lines().filter_map(|line| line.strip_prefix("CJIN_ENV ")) {
            session_rows(ctx, data, &mut rows).map_err(|message| pending(message))?;
        }
        rows.extend(carried);
        rows.push(ctx.evaluator.now(DECL, "platform"));
        Ok((Discovery { rows, tests, ignored: vec![] }, uncollected))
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
