//! One test file's selected tests run together, untraced (ruling 59), and read back test by test.
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{session, DECL, ENV};
use cjin_runner::{past_limit, wait_bounded, TEST_DEADLINE};
use std::process::{Command, Stdio};
use std::time::Instant;

impl Swift<'_> {
    /// Runs `cases`, all of one file, with one `swift test --skip-build` and one exact `--filter` per test, as SwiftPM is
    /// normally run (no switch turns its sandbox off), given 30 s for each test; reads each test's end from XCTest's
    /// lines and Swift Testing's xUnit file, and, for a Swift Testing test the file does not end (the run was stopped
    /// or killed before it was written), the failure its console lines say. A result covers what its test target is
    /// built from (its group), as the build saw it: a file of it changed since the build leaves the tests to run
    /// again, but keeps each failure the run reported, as the failure of the code that was built (ruling 73). A test
    /// with no end in the output is unknown (the run is retried test by test); a result for a test not asked for
    /// refuses the run; a skipped test is an error, never a pass; a test that passed though its own time passed 30 s
    /// is its error.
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
        let built = self.build(runner, &package).map_err(|e| format!("4:{e}"))?;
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
        for id in &ids {
            command.args(["--filter", &filter(id)]);
        }
        command.arg("--xunit-output").arg(&xunit).current_dir(ctx.evaluator.top().join(&package.root));
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        self.note(UNTRACED);
        let started = Instant::now();
        let mut child = cjin_runner::own_group(&mut command).spawn().map_err(|e| format!("4:{swift} test: {e}"))?;
        let pipes = cjin_runner::Pipes::take(&mut child);
        let status = wait_bounded(&mut child, TEST_DEADLINE * cases.len() as u32)?;
        let wall = started.elapsed().as_millis() as i64;
        let (out, err) = pipes.finish();
        let output = format!("{}{}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
        let xml = std::fs::read_to_string(&testing_xml).unwrap_or_default();
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        ctx.evaluator.forget();
        let mut members = self.covered(&swift, &package, &target)?;
        let moved = members.iter().find(|row| built.get(&row.name) != Some(&row.hash)).map(|row| row.name.clone());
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
        rows.sort();
        let base = TestRun {
            leftovers: Vec::new(), input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
            duration_ms: wall, rows, group: Some((name, group_row.hash, members)),
        };
        let mut ended = xctest(&output, &module);
        ended.extend(testing(&xml));
        said_failed(&mut ended, &ids, &module, &output);
        if let Some(moved) = moved {
            let message = format!("{}: {moved} changed after the Swift build; its tests run again on the next build.", case.id);
            return Err(reported(&ids, &ended, &base).unwrap_or(RunError::Pending {
                message, fault: None, tracer_fault: false, tree_changed: true, retry_on_change: None,
            }));
        }
        let Some(status) = status else {
            if let Some(kept) = reported(&ids, &ended, &base) {
                return Err(kept);
            }
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            let why = format!("it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.",
                TEST_DEADLINE.as_secs());
            return Ok(vec![TestRun { why, output, ..base }]);
        };
        if let Some(stray) = ended.keys().find(|id| !ids.contains(id)) {
            if let Some(kept) = reported(&ids, &ended, &base) {
                return Err(kept);
            }
            let message = format!(
                "{}: swift test also gave a result for {stray}, which was not asked for, so no result of the run is kept.", case.id
            );
            return Err(RunError::Pending { message, fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None });
        }
        let found: Vec<Option<&End>> = ids.iter().map(|id| ended.get(id)).collect();
        if let Some(missing) = found.iter().position(Option::is_none) {
            return Err(reported(&ids, &ended, &base).unwrap_or_else(|| RunError::unknown(&cases[missing].id)));
        }
        let failed = found.iter().flatten().any(|end| end.outcome != "pass");
        if !status.success() && !failed {
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            let why = format!("swift test exited with {status} though the test passed");
            return Ok(vec![TestRun { why, output, ..base }]);
        }
        let own: f64 = found.iter().flatten().map(|end| end.seconds).sum();
        let overhead = (wall - (own * 1000.0) as i64).max(0) / cases.len() as i64;
        Ok(found.into_iter().flatten().map(|end| {
            let (outcome, why) = match end.outcome.as_str() {
                "skipped" => ("error".to_string(), "the test was skipped when run, so it proves nothing".to_string()),
                other => (other.to_string(), String::new()),
            };
            let own_ms = (end.seconds * 1000.0) as i64;
            let mut run = TestRun { outcome, why, output: end.output.clone(), duration_ms: overhead + own_ms, ..base.clone() };
            past_limit(&mut run, own_ms);
            run
        }).collect())
    }
}

/// Gives each Swift Testing test of `ids` (of test target `module`) that has no end a failure, where the console
/// lines in `output` say it recorded an issue or failed (`testing_failed`) and it is the only one of `ids` that bears
/// the name printed.
fn said_failed(ended: &mut std::collections::BTreeMap<String, End>, ids: &[String], module: &str, output: &str) {
    let name = |id: &str| id.strip_prefix(module).and_then(|rest| rest.strip_prefix('.')).map(|rest| rest.rsplit('/').next().unwrap_or(rest).to_string());
    for (printed, lines) in testing_failed(output) {
        let mut bearing = ids.iter().filter(|id| id.ends_with(')') && name(id).as_deref() == Some(printed.as_str()));
        if let (Some(id), None) = (bearing.next(), bearing.next()) {
            ended.entry(id.clone()).or_insert(End { outcome: "fail".into(), seconds: 0.0, output: lines });
        }
    }
}

/// The failures the run reported for `ids` (an end other than a pass or a skip), each in its place, as a partial result
/// whose other tests run again alone (ruling 73); None when it reported none.
fn reported(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = ids.iter().map(|id| {
        let end = ended.get(id).filter(|end| end.outcome != "pass" && end.outcome != "skipped")?;
        Some(TestRun { outcome: end.outcome.clone(), output: end.output.clone(), duration_ms: (end.seconds * 1000.0) as i64, ..base.clone() })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}
