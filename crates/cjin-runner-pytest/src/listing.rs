use super::{bootstrap, nodes, python_env, session_rows, Pytest};
use crate::collection::collection;
use crate::failed::Failed;
use crate::holding_root::holding_root;
use cjin_cases::RunnerConfig;
use cjin_rows::{session, DECL};
use cjin_runner::{Discovery, ListingError, Uncollected};
use std::time::{Duration, SystemTime};

impl Pytest<'_> {
    pub(crate) fn listing(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        let ctx = &self.ctx;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let roots = ctx.config.runner(&runner.name).map_or(&[][..], |r| r.roots.as_slice());
        let boundary = serde_json::Value::from(holding_root(roots, root));
        let script = format!("{}\nrunner_root = {boundary}\n{}", bootstrap(ctx), include_str!("collect.py"));
        let target = if root.is_empty() { "." } else { root };
        let args: Vec<String> =
            ["-c", &script, "--collect-only", "--rootdir=.", "-q", "-p", "no:cacheprovider", target]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let env = python_env(ctx);
        let started = SystemTime::now();
        let mut run = ctx.tracer.trace(
            &python,
            &args,
            ctx.evaluator.top(),
            &session::inherited(&ctx.config.caller_env, true),
            &env,
            cjin_runner::build_limit().0.min(Duration::from_secs(300)),
            ctx.tools,
        );
        if cjin_runner::stop_requested() {
            return Err(cjin_runner::told_to_stop(&format!("Listing {root}")).into());
        }
        let (nodes, reports) = match collection(&run.output, run.code) {
            Ok(found) => (found.nodes, Ok(found.uncollected)),
            Err(error) => (nodes::nodes(&run.output), Err(error)),
        };
        let tests: Vec<_> = nodes.into_iter().map(|node| format!("{}:{node}", runner.name)).collect();
        let pending = |message, tracer_fault| ListingError::Pending { message, tracer_fault, tests: tests.clone() };
        if let Some(error) = cjin_execution::startup_error(root, &run.unseen) {
            return Err(error.into());
        }
        let mut rows = Vec::new();
        ctx.register_utilities(&mut run, &mut rows);
        let met = cjin_execution::take_protected(&mut run.unseen);
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(met);
        if !run.unseen.is_empty() {
            return Err(pending(format!("the tracer could not see {} while listing {root}.", run.unseen.join(", ")), true));
        }
        if !run.leftovers.is_empty() {
            return Err(pending(format!("Listing {root} left child processes running {:?}.", run.leftovers), false));
        }
        let uncollected = reports.map_err(|error| {
            let message = match error {
                Failed::Exit => {
                    let tail: Vec<_> = run.output.lines().rev().take(20).collect();
                    format!("Listing {root} failed ({}):\n{}", run.why, tail.into_iter().rev().collect::<Vec<_>>().join("\n"))
                }
                Failed::Incomplete => format!("incomplete pytest listing for {root}."),
            };
            pending(message, true)
        })?;
        let read = ctx.read_rows(&run);
        if let Some(file) = read.untracked.first() {
            let message = cjin_execution::untracked_read(&format!("Listing {root}"), file);
            return Err(pending(message, false));
        }
        rows.extend(read.rows);
        rows.extend(ctx.evaluator.list_rows(root));
        for data in run.output.lines().filter_map(|line| line.strip_prefix("CJIN_ENV ")) {
            session_rows(ctx, data, &mut rows).map_err(|message| pending(message, true))?;
        }
        rows.extend(session::common(&ctx.config.caller_env).map(|key| ctx.evaluator.now(cjin_rows::ENV, key)));
        rows.push(ctx.evaluator.now(DECL, "platform"));
        if let Some(file) = ctx.evaluator.changed_since(&rows, started) {
            return Err(ListingError::changed(format!("{file} changed during the pytest listing of {root}")));
        }
        Ok((Discovery { rows, tests, ignored: vec![] }, uncollected))
    }
}
