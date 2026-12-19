use super::*;
use cjin_cases::TestKind;
use cjin_rows::{session, DECL, ENV};
use cjin_runner::{past_limit, run_reason, wait_watched, Reason, Waited, TEST_DEADLINE};
use std::process::{Command, Stdio};
use std::time::Instant;

impl Swift<'_> {
    pub(crate) fn run_untraced(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let ctx = &self.ctx;
        let case = *cases.first().ok_or_else(|| "empty swift selection".to_string())?;
        let runner = ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let file = case.file();
        let mut ids = Vec::new();
        for c in cases {
            match &c.kind {
                TestKind::Swift { node } if c.runner == case.runner && c.file() == file => {
                    ids.push(node.split_once("::").map_or(node.as_str(), |(_, id)| id).to_string());
                }
                _ => return Err(format!("{} is outside the selected swift file", c.id).into()),
            }
        }
        let package = self.package(runner, &file)?;
        let found = package.test_target_of(&file).ok_or_else(|| RunError::unknown(&case.id))?;
        let (target, module) = (found.name.clone(), found.module.clone());
        let tool_fault = |e: String| RunError::from(
            if e.starts_with("1:") || e.starts_with("4:") || cjin_runner::at_bound(&e) || cjin_runner::ended_by_stop(&e) { e } else { format!("4:{e}") },
        );
        let begun = cjin_execution::begin(ctx);
        let built = self.build(runner, &package, "build-timeout").map_err(tool_fault)?;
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
        let mut command = Command::new(&swift);
        command.args(["test", "--skip-build", "--scratch-path"]).arg(&scratch);
        command.args(crate::filter_args::filter_args(&ids));
        command.arg("--xunit-output").arg(&xunit).current_dir(ctx.evaluator.top().join(&package.root));
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        self.note(UNTRACED);
        let started = Instant::now();
        if cjin_runner::stop_requested() {
            return Err(RunError::Bounded { message: cjin_runner::told_to_stop(&case.id), kept: vec![None; cases.len()] });
        }
        let mut child = cjin_runner::own_group(&mut command).spawn().map_err(|e| format!("4:{swift} test: {e}"))?;
        let (pipes, watch) = cjin_runner::Pipes::watched(&mut child, test_ended);
        let (limit, by_bound) = cjin_runner::test_limit(cases.len());
        let waited = wait_watched(&mut child, limit, (cases.len() > 1).then_some((&watch, TEST_DEADLINE)))?;
        let status = match waited {
            Waited::Exited(status) => Some(status),
            Waited::Limit | Waited::Quiet | Waited::Told => None,
        };
        let wall = started.elapsed().as_millis() as i64;
        let drained = pipes.drain();
        if drained.held && status.is_some() {
            cjin_runner::held_open(&swift);
        }
        let output = format!("{}{}", String::from_utf8_lossy(&drained.stdout), String::from_utf8_lossy(&drained.stderr));
        let xml = std::fs::read_to_string(&testing_xml).unwrap_or_default();
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        ctx.evaluator.forget();
        let mut members = self.covered(&swift, &package, &target)?;
        let moved = members.iter().find(|row| built.get(&row.name) != Some(&row.hash)).map(|row| row.name.clone());
        let outside = ctx.evaluator.changed_since(&begun.outside, begun.started);
        if moved.is_some() {
            for row in &mut members {
                if let Some(hash) = built.get(&row.name) {
                    row.hash = hash.clone();
                }
            }
        }
        let mut rows = vec![ctx.evaluator.now(DECL, "platform")];
        rows.extend(session::common(&ctx.config.caller_env).into_iter().map(|var| ctx.evaluator.now(ENV, var)));
        let name = cjin_rows::build_group(&format!("swift:{}", package.closure(&target).iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join("+")));
        let group_row = cjin_rows::group_row(&name, &members);
        rows.push(group_row.clone());
        rows.extend(begun.outside.iter().cloned());
        rows.sort();
        let base = TestRun {
            leftovers: Vec::new(), reason: None, input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
            duration_ms: wall, rows, group: Some((name, group_row.hash, members)),
        };
        let mut ended = xctest(&output, &module);
        ended.extend(testing(&xml));
        said_failed(&mut ended, &ids, &module, &output);
        if status.is_none() {
            said_passed(&mut ended, &ids, &module, &output);
        }
        let change = moved.map(|file| format!("{}: {file} changed after the Swift build; its tests run again on the next build.", case.id))
            .or_else(|| outside.map(|file| cjin_rows::changed_while(&file, &case.id)));
        if let Some(message) = change {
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
            let why = format!("it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.",
                TEST_DEADLINE.as_secs());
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
                    Err(e) => return tool_fault(e),
                    Ok(false) => return RunError::gone(id),
                    Ok(true) => {}
                }
                #[cfg(unix)]
                let signal = std::os::unix::process::ExitStatusExt::signal(&status);
                #[cfg(not(unix))]
                let signal = None;
                RunError::no_result(id, run_reason(false, status.code(), signal, false))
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

fn test_ended(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with("Test Case '") {
        return [" passed (", " failed (", " skipped"].iter().any(|said| line.contains(said));
    }
    line.contains("Test ") && [" passed after ", " failed after ", " skipped"].iter().any(|said| line.contains(said))
}

fn finished(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Vec<Option<TestRun>> {
    ids.iter().map(|id| ended.get(id).map(|end| result(end, base, 0))).collect()
}

fn result(end: &End, base: &TestRun, overhead: i64) -> TestRun {
    let why = if end.outcome == "skipped" { String::new() } else { end.why.clone() };
    let own_ms = (end.seconds * 1000.0) as i64;
    let mut run = TestRun {
        reason: Some(run_reason(end.reported, None, None, false)),
        outcome: end.outcome.clone(), why, output: end.output.clone(), duration_ms: overhead + own_ms, ..base.clone()
    };
    past_limit(&mut run, own_ms);
    run
}

fn reported(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = ids.iter().map(|id| {
        let end = ended.get(id).filter(|end| end.outcome != "pass" && end.outcome != "skipped")?;
        Some(result(end, base, 0))
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
