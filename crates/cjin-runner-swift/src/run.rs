use super::*;
use crate::finished::finished;
use crate::reported::reported;
use crate::result::result;
use cjin_rows::{DECL, ENV};
use cjin_runner::{run_reason, wait_watched, Reason, Waited};
use std::process::Stdio;
use std::time::Instant;

impl Swift<'_> {
    pub(crate) fn run_untraced(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.ctx;
        let case = *cases.first().ok_or_else(|| "empty swift selection".to_string())?;
        let runner = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let file = case.file();
        let ids = selected_ids::selected_ids(cases, case, &file)?;
        let package = self.package(runner, &file)?;
        let found = package.test_target_of(&file).ok_or_else(|| RunError::unknown(&case.id))?;
        let (target, module) = (found.name.clone(), found.module.clone());
        let (built, mut inputs) = self.build(runner, &package, "build-timeout").map_err(cjin_runner::tool_fault)?;
        let swift = self.swift(Some(runner));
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
        let started = Instant::now();
        if cjin_runner::stop_requested() {
            return Err(RunError::Bounded { message: cjin_runner::refused_by_stop(&case.id), kept: vec![None; cases.len()] });
        }
        let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&cmd, None, &[], false)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))
            .map_err(|e| cjin_runner::start_fault(&cmd, e))?;
        let (pipes, watch) = cjin_runner::Pipes::watched(&mut child, test_ended::test_ended);
        let (limit, by_bound) = cjin_runner::test_limit(cases.len());
        let waited = wait_watched(&mut child, &mut family, limit, (cases.len() > 1).then_some((&watch, cjin_runner::test_deadline())))?;
        let status = match waited {
            Waited::Exited(status) => Some(status),
            Waited::Limit | Waited::Quiet | Waited::Told => None,
        };
        let wall = started.elapsed().as_millis() as i64;
        let drained = pipes.drain();
        crate::note_held::note_held(&swift, status.is_some(), &drained);
        let output = format!("{}{}", String::from_utf8_lossy(&drained.stdout), String::from_utf8_lossy(&drained.stderr));
        let xml = std::fs::read_to_string(&testing_xml).unwrap_or_default();
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        ctx.evaluator.forget();
        let (mut members, mut untracked) = self.covered(&swift, &package, &target)?;
        untracked.extend(inputs.remove(&target).into_iter().flatten());
        let moved = moved_since_build::moved_since_build(&mut members, &built);
        let name = cjin_rows::build_group(&format!("swift:{}", package.closure(&target).iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join("+")));
        let group_row = cjin_rows::group_row(&name, &members);
        rows.push(group_row.clone());
        rows.sort();
        let base = TestRun {
            leftovers: Vec::new(), reason: None, input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
            duration_ms: wall, rows, group: Some((name, group_row.hash, members)),
            untracked: untracked.into_iter().collect(),
        };
        let mut ended = xctest(&output, &module);
        ended.extend(testing(&xml));
        said_failed(&mut ended, &ids, &module, &output);
        if status.is_none() {
            said_passed(&mut ended, &ids, &module, &output);
        }
        if let Some(moved) = moved {
            self.forget_listings();
            let message = format!("{}: {moved} changed after the Swift build; its tests run again on the next build.", case.id);
            return Err(reported(&ids, &ended, &base).unwrap_or(RunError::Pending {
                message, fault: None, tracer_fault: false, tree_changed: true, retry_on_change: None,
                reads: Vec::new(),
            }));
        }
        let Some(status) = status else {
            if waited == Waited::Quiet {
                return Err(RunError::Partial(finished(&ids, &ended, &base)));
            }
            if waited == Waited::Told {
                return Err(RunError::Bounded { message: cjin_runner::told_to_stop(&case.id), kept: finished(&ids, &ended, &base) });
            }
            if by_bound {
                return Err(RunError::Bounded { message: cjin_runner::stopped_at_bound(&case.id, limit), kept: finished(&ids, &ended, &base) });
            }
            if let Some(kept) = reported(&ids, &ended, &base) {
                return Err(kept);
            }
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            let why = cjin_runner::slow_test(None);
            return Ok(vec![TestRun { reason: Some(Reason::Limit), why, output, ..base }]);
        };
        if let Some(stray) = ended.keys().find(|id| !ids.contains(id)) {
            if let Some(kept) = reported(&ids, &ended, &base) {
                return Err(kept);
            }
            let message = format!(
                "{}: swift test also gave a result for {stray}, which was not asked for, so no result of the run is kept.", case.id
            );
            return Err(RunError::Pending { reads: Vec::new(), message, fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None });
        }
        let found: Vec<Option<&End>> = ids.iter().map(|id| ended.get(id)).collect();
        if let Some(missing) = found.iter().position(Option::is_none) {
            return Err(reported(&ids, &ended, &base).unwrap_or_else(|| {
                let id = &cases[missing].id;
                if cases.len() > 1 {
                    return RunError::unknown(id);
                }
                let listed_now = |name: &str| -> Result<bool, String> {
                    Ok(self.listed_now(&swift, &scratch, &package.root)?.lines().any(|line| line.trim() == name))
                };
                match listed_now(&ids[missing]) {
                    Err(e) => return cjin_runner::tool_fault(e).into(),
                    Ok(false) => return RunError::gone(id),
                    Ok(true) => {}
                }
                RunError::no_result(id, run_reason(false, status.code(), cjin_runner::exit_signal(&status), false))
            }));
        }
        let failed = found.iter().flatten().any(|end| matches!(end.outcome.as_str(), "fail" | "error"));
        if !status.success() && !failed {
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            let said = if found.iter().flatten().any(|end| end.outcome == "skipped") { "was skipped" } else { "passed" };
            let why = format!("swift test exited with {status} though the test {said}");
            return Ok(vec![TestRun { reason: Some(Reason::Unclear), why, output, ..base }]);
        }
        let own: f64 = found.iter().flatten().map(|end| end.seconds).sum();
        let overhead = (wall - (own * 1000.0) as i64).max(0) / cases.len() as i64;
        Ok(found.into_iter().flatten().map(|end| result(end, &base, overhead)).collect())
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
