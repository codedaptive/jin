mod collected;
mod listing_reads;
mod failed;
mod nodes;
mod notes;
mod collection;
#[cfg(test)]
mod collection_tests;
mod holding_root;
#[cfg(test)]
mod holding_root_tests;
use collection::collection;
use failed::Failed;
use holding_root::holding_root;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
mod node_selection;
mod scans;
mod stored_file;
#[cfg(test)]
mod stored_file_tests;
mod python_env;
use python_env::python_env;
mod results;
mod test_file_unread;
#[cfg(test)]
mod test_file_unread_tests;
mod tool_missing;
mod trace;
mod packages;
pub use packages::packages;
mod pytest;
mod pytest_bridge;
pub use pytest::Pytest;
pub use pytest_bridge::Pytest;
use cjin_rows::{session, DECL};
use cjin_runner::{Discovery, ListingCall, ListingError, RunError, Runner, TestRun, Uncollected};
pub const SCAN_WRITER: &str = include_str!("writer.py");

impl Runner for Pytest<'_> {
    fn list(&self, call: &ListingCall) -> Result<Discovery, ListingError> {
        let (discovery, uncollected) = self.list_collected(call)?;
        if uncollected.is_empty() {
            return Ok(discovery);
        }
        let root = call.root;
        let message = uncollected.into_iter().map(|file| {
            format!("Listing {root}: pytest could not collect {}:\n{}", file.path, file.output)
        }).collect::<Vec<_>>().join("\n");
        Err(ListingError::Pending { message, tracer_fault: false, tests: discovery.tests })
    }

    fn list_collected(&self, call: &ListingCall) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        let (runner, root) = (call.runner, call.root);
        let ctx = &self.ctx;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let roots = ctx.config.runner(&runner.name).map_or(&[][..], |r| r.roots.as_slice());
        let boundary = serde_json::Value::from(holding_root(roots, root));
        let script = format!("{}\nrunner_root = {boundary}\n{}", bootstrap(ctx), include_str!("collect.py"));
        let target = if root.is_empty() { "." } else { root };
        let args: Vec<String> =
            ["-c", &script, "--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", target]
                .iter().map(|s| s.to_string()).collect();
        let env = python_env(ctx);
        let carried: Vec<_> = ctx.config.caller_env.iter()
            .map(|key| ctx.evaluator.now(cjin_rows::ENV, key)).collect();
        let (limit, bounded) = cjin_runner::build_limit(Some(call.end));
        let timeout = || cjin_runner::stopped_text(&format!("Listing {root}"), cjin_runner::build_deadline(), bounded, "listing-timeout").into();
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop(&format!("Listing {root}")).into());
        }
        if limit.is_zero() {
            return Err(timeout());
        }
        let mut run = ctx.tracer.trace(&python, &args, ctx.evaluator.top(),
            &session::inherited(&ctx.config.caller_env, true), &env, limit);
        let untraced = cjin_execution::take_untraced(&mut run.unseen);
        if let Some(reason) = &untraced {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "{}: tracer could not start: {reason}; listed untraced: {root}, made again on any change", runner.name
            ));
        }
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop(&format!("Listing {root}")).into());
        }
        if run.over_limit {
            return Err(timeout());
        }
        if let Some(fault) = tool_missing::tool_missing(run.not_installed, &run.output, &python) {
            return Err(ListingError::Fatal(fault));
        }
        let (nodes, reports) = match collection(&run.output, run.code) {
            Ok(found) => (found.nodes, Ok(found.uncollected)),
            Err(error) => (nodes::nodes(&run.output), Err(error)),
        };
        let tests: Vec<_> = nodes.into_iter().map(|node| format!("{}:{node}", runner.name)).collect();
        let pending = |message| ListingError::Pending { message, tracer_fault: false, tests: tests.clone() };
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
                Failed::Exit => {
                    let tail: Vec<_> = run.output.lines().rev().take(20).collect();
                    format!("Listing {root} failed ({}):\n{}", run.why, tail.into_iter().rev().collect::<Vec<_>>().join("\n"))
                }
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
        if untraced.is_some() {
            rows.extend(cjin_execution::widest_cover(ctx));
            rows.extend(ctx.evaluator.list_rows(""));
        }
        Ok((Discovery { rows, tests, ignored: vec![], needs_features: Vec::new(), needs_features_folders: Default::default() }, uncollected))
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
