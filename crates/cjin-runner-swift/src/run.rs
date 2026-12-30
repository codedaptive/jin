use super::*;
use crate::finished::finished;
use crate::reported::reported;
use cjin_rows::{Reason, DECL, ENV};
use cjin_runner::{wait_watched, Ending, RunFault, StepFault, Waited};
use std::time::{Instant, SystemTime};

impl Swift<'_> {
    pub(crate) fn run_untraced(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.ctx;
        let case = *cases.first().ok_or_else(|| "empty swift selection".to_string())?;
        let runner = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let file = case.file();
        let ids = selected_ids::selected_ids(cases, case, &file)?;
        let key = self.package_key(runner, &file)?;
        let attach = package_error::package_error(&self.bound_faults, &key);
        let swift = self.swift(Some(runner));
        let package = self.package_at(&swift, &key, &key).map_err(attach)
            .map_err(cjin_runner::before_start)?;
        let found = package.test_target_of(&file).ok_or_else(|| RunError::unknown(&case.id))?;
        let (target, module) = (found.name.clone(), found.module.clone());
        let (built, mut inputs) = self.build(runner, &package, "build-timeout")
            .map_err(tool_fault).map_err(attach).map_err(cjin_runner::before_start)?;
        let scratch = self.scratch(&package.root)?;
        std::fs::create_dir_all(ctx.state).map_err(|e| format!("4:cannot prepare a swift run: {e}"))?;
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let xunit = ctx.state.join(format!("swift-{}-{n}.xml", std::process::id()));
        let testing_xml = ctx.state.join(format!("swift-{}-{n}-swift-testing.xml", std::process::id()));
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        let mut cmd = procio::Cmd::new(&swift);
        cmd.args = vec!["test".into(), "--skip-build".into(), "--scratch-path".into(), (&scratch).into(),
            "--cache-path".into(), self.package_cache().into()];
        cmd.args.extend(crate::filter_args::filter_args(&ids).into_iter().map(std::ffi::OsString::from));
        cmd.args.push("--xunit-output".into());
        cmd.args.push((&xunit).into());
        cmd.cwd = Some(ctx.evaluator.top().join(&package.root));
        self.note(UNTRACED);
        let mut rows = vec![ctx.evaluator.now(DECL, "platform")];
        rows.extend(ctx.config.caller_env.iter().map(|var| ctx.evaluator.now(ENV, var)));
        let (started, started_monotonic) = (SystemTime::now(), Instant::now());
        let (limit, by_bound) = cjin_runner::test_limit(cases.len());
        let (mut child, mut family) = spawn_test::spawn_test(&cmd, cases, ctx.permit, cjin_runner::deadline())?;
        let pipes = cjin_runner::Pipes::take(&mut child);
        let limited_at = Instant::now() + limit;
        let waited = wait_watched(&mut child, &mut family, limited_at)?;
        let (ended_at, ended_monotonic) = (SystemTime::now(), Instant::now());
        let status = match &waited {
            Waited::Exited(status) => Some(*status),
            Waited::Limit | Waited::Told | Waited::Bound => None,
        };
        let wall = i64::try_from(started_monotonic.elapsed().as_millis()).ok();
        let drained = pipes.drain();
        crate::note_held::note_held(&swift, status.is_some(), &drained);
        let output = format!("{}{}", String::from_utf8_lossy(&drained.stdout), String::from_utf8_lossy(&drained.stderr));
        let xml = std::fs::read_to_string(&testing_xml).unwrap_or_default();
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        ctx.evaluator.forget();
        let mut untracked = inputs.remove(&target).unwrap_or_default();
        let mut group = None;
        let coverage = self.covered(&swift, &package, &target).map(|(mut members, extra)| {
            untracked.extend(extra);
            let moved = moved_since_build::moved_since_build(&mut members, &built);
            if moved.is_some() {
                self.forget_listings();
            }
            let name = cjin_rows::build_group(&format!("swift:{}", package.closure(&target).iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join("+")));
            let group_row = cjin_rows::group_row(&name, &members);
            group = Some((name, group_row.hash.clone(), members));
            rows.push(group_row);
            moved
        });
        rows.sort();
        let base = TestRun {
            build_records: Default::default(),
            leftovers: Vec::new(), reason: None, input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
            duration_ms: wall, file_duration_ms: None, rows, group, untracked: untracked.into_iter().collect(), fault: None,
            started, started_monotonic, ended_at, ended_monotonic, evidence: Default::default(),
        };
        let mut ended = xctest(&output, &module);
        ended.extend(testing(&xml));
        said_failed(&mut ended, &ids, &module, &output);
        if status.is_none() {
            said_passed(&mut ended, &ids, &module, &output);
        }
        let input_error = || match coverage {
            Err(e) => Some(attach(e)),
            Ok(None) => None,
            Ok(Some(moved)) => Some(reported(&ids, &ended, &base).unwrap_or_else(|| RunError::from(Ending::Pending {
                message: format!("{}: {moved} changed after the Swift build; its tests run again on the next build.", case.id),
                fault: None, tracer_fault: false, unkept: Some(cjin_runner::Unkept::Changed(moved)), retry_on_change: None, reads: Vec::new(),
            }))),
        };
        if let Some(error) = interrupted::interrupted(
            waited, by_bound, &case.id, limit, limited_at, cjin_runner::stop_requested_at(), input_error,
            || finished(&ids, &ended, &base),
        ) {
            return Err(error);
        }
        let Some(status) = status else {
            if let Some(kept) = reported(&ids, &ended, &base) {
                return Err(kept);
            }
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            return Ok(vec![limited(base, output, ended.get(&ids[0]))]);
        };
        exited::exited(cases, &ids, &ended, base, output, status, |name| {
            self.listed_now(&swift, &scratch, &package.root)
                .map(|listed| listed.lines().any(|line| line.trim() == name))
                .map_err(tool_fault).map_err(attach)
        })
    }
}

fn limited(base: TestRun, output: String, end: Option<&crate::End>) -> TestRun {
    let duration_ms = end.and_then(|end| crate::result::result(end, &base).duration_ms);
    let file_duration_ms = cjin_runner::unowned_ms(base.duration_ms, [duration_ms]);
    TestRun {
        reason: Some(Reason::Limit), why: cjin_runner::slow_test(None), output,
        duration_ms, file_duration_ms, ..base
    }
}

fn tool_fault(fault: StepFault) -> StepFault {
    match fault {
        StepFault::Run(RunFault::Failed(message)) => StepFault::Run(RunFault::Failed(cjin_runner::tool_fault(message))),
        other => other,
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
