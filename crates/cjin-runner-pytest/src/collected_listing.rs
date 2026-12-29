use crate::{
    bootstrap::bootstrap, collection::collection, failed::Failed, listing_failed::listing_failed,
    listing_incomplete::listing_incomplete, listing_reads, nodes,
    python_env::python_env, script_file, session_rows::session_rows, Pytest,
};
use cjin_cases::RunnerConfig;
use cjin_rows::{session, DECL};
use cjin_runner::{stopped_fault, Discovery, ListingError, MetFault, RunFault, StepFault, StopKind};
use std::ffi::OsStr;
use std::time::Instant;

impl Pytest<'_> {
    pub(crate) fn collected_listing(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let python = runner.program.clone().unwrap_or_else(|| "python3".to_string());
        let boundary = serde_json::Value::from(self.runner_root(runner, root));
        let script = format!("{}\nrunner_root = {boundary}\n{}", bootstrap(ctx), include_str!("collect.py"));
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = ctx.state.join(format!("listing-{}-{n}.script", std::process::id()));
        let since = Instant::now();
        let started = cjin_execution::begin(ctx);
        let judge = |rows: &[cjin_rows::Row], met| {
            ctx.changed_first(started, since, root, rows, &[], StepFault::Tool(met).into())
        };
        std::fs::create_dir_all(ctx.state).and_then(|_| script_file::script_file(&path, &script))
            .map_err(|e| judge(&[], MetFault {
                fault: cjin_cases::ToolFault::internal(), cause: format!("cannot prepare pytest listing: {e}"), met: Instant::now(),
            }))?;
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
        if let Some(met) = cjin_execution::no_temp_folder(&run) {
            return Err(ListingError::Fatal(met.fault.error(&met.cause)));
        }
        if run.refused {
            let kind = cjin_runner::launch_refused().unwrap_or(StopKind::Refused);
            return Err(stopped_fault(kind, &format!("Listing {root}")).into());
        }
        if run.over_limit {
            if bounded {
                return Err(stopped_fault(StopKind::Bound, &format!("Listing {root}")).into());
            }
            return Err(judge(&[], cjin_runner::own_limit_fault(
                &format!("Listing {root}"), limit, "listing-timeout", run.seen.unwrap_or_else(Instant::now),
            )));
        }
        if cjin_runner::ended_after_stop(run.seen, cjin_runner::stop_requested_at()) {
            let kind = cjin_runner::run_ended_by(bounded).unwrap_or(StopKind::Ended);
            return Err(stopped_fault(kind, &format!("Listing {root}")).into());
        }
        let command = format!("{python} --collect-only {target}");
        if let Some(start) = run.fault.as_ref().filter(|start| cjin_runner::deadline().is_some_and(|end| start.met >= end)) {
            let message = cjin_runner::cut_text(&format!("Listing {root}"));
            let fault = Some(MetFault::new(&python, &command, &start.cause, &start.reason, start.met));
            return Err(ListingError::Pending { message, stop: Some(StopKind::Bound), tracer_reason: None, tests: Vec::new(), fault, changed: None });
        }
        if run.fault.is_none() && run.seen.is_some_and(|seen| cjin_runner::past_bound(seen, cjin_runner::deadline())) {
            return Err(RunFault::Stopped(StopKind::Bound, cjin_runner::cut_text(&format!("Listing {root}"))).into());
        }
        let exit_unseen = run.seen.is_none_or(|seen| cjin_runner::past_bound(seen, cjin_runner::deadline()));
        if let Some(start) = run.fault.as_ref().filter(|_| !run.not_installed && exit_unseen) {
            return Err(judge(&carried, MetFault::new(&python, &command, &start.cause, &start.reason, start.met)));
        }
        if run.not_installed {
            return Err(judge(&[], MetFault::new(&python, &command, "not installed", "tool-missing",
                run.fault.as_ref().map_or_else(Instant::now, |start| start.met))));
        }
        if run.code.is_none() && run.signal.is_none() {
            let met = match &run.fault {
                Some(start) => MetFault::new(&python, &command, &start.cause, &start.reason, start.met),
                None => MetFault {
                    fault: cjin_cases::ToolFault::internal(),
                    cause: format!("{python}: {command}: {}", run.why),
                    met: run.seen.unwrap_or_else(Instant::now),
                },
            };
            return Err(judge(&[], met));
        }
        let mut rows = Vec::new();
        let forbidden = run.unseen.iter().any(|entry| cjin_execution::trace_forbidden(entry));
        ctx.register_utilities(&mut run, &mut rows);
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).extend(cjin_execution::take_protected(&mut run.unseen));
        let missed = forbidden || !run.unseen.is_empty();
        if !run.unseen.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "the tracer could not see {} while listing {root}.", run.unseen.join(", ")
            ));
        }
        let (nodes, reports) = match collection(&run.output, run.code) {
            Ok(found) => (found.nodes, Ok(found.uncollected)),
            Err(Failed::Incomplete(why)) => {
                rows.extend(listing_reads::listing_reads(ctx.read_rows(&run), &|file| ctx.evaluator.now(cjin_rows::WT, file)));
                return Err(judge(&rows, listing_incomplete(
                    &python, &command, &why, run.seen.unwrap_or_else(Instant::now),
                )));
            }
            Err(Failed::Exit) => (nodes::nodes(&run.output), Err(())),
        };
        let tests: Vec<_> = nodes.into_iter().map(|node| format!("{}:{node}", runner.name)).collect();
        let repository = ctx.repository_reads(&run);
        let (no_reads, untracked) = (repository.rows.is_empty(), repository.untracked.clone());
        let read = ctx.with_programs(&run, repository);
        let reports = reports.map_err(|()| {
            let signal = run.signal.map(|n| format!("signal {}", cjin_runner::signal_name(n)));
            let message = listing_failed(root, run.code, signal.as_deref().unwrap_or(&run.why), &run.output);
            (format!("1:{message}"), untracked, no_reads)
        });
        rows.extend(listing_reads::listing_reads(read, &|file| ctx.evaluator.now(cjin_rows::WT, file)));
        rows.extend(ctx.evaluator.list_rows(root));
        let mut env_lost = false;
        for data in run.output.lines().filter_map(|line| line.strip_prefix("CJIN_ENV ")) {
            if session_rows(ctx, data, &mut rows).is_err() {
                if reports.is_ok() {
                    return Err(judge(&rows, listing_incomplete(&python, &command,
                        "the listing's CJIN_ENV line cannot be read", run.seen.unwrap_or_else(Instant::now))));
                }
                env_lost = true;
            }
        }
        rows.extend(carried);
        rows.push(ctx.evaluator.now(DECL, "platform"));
        let roles = cjin_runner::test_file_roles(runner, &tests, &Default::default());
        let keep = |uncollected| ctx.kept_listing(started, root, Discovery { rows, tests, ignored: vec![], uncollected, roles });
        match reports {
            Ok(uncollected) => keep(uncollected),
            Err((message, untracked, no_reads)) => failed_collection(
                message, &untracked, run.signal.is_some() || no_reads || missed || env_lost, || keep(vec![]),
            ),
        }
    }
}

fn failed_collection(
    message: String, untracked: &[String], unreliable: bool,
    keep: impl FnOnce() -> Result<Discovery, ListingError>,
) -> Result<Discovery, ListingError> {
    if !untracked.is_empty() {
        return Err(ListingError::Fatal(cjin_runner::untracked_detail(&message, untracked, "pytest collection")));
    }
    let discovery = keep()?;
    if unreliable {
        return Err(ListingError::Fatal(message));
    }
    Err(ListingError::Failed { message, reads: discovery.rows })
}
