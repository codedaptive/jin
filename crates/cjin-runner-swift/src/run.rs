//! One test file's selected tests run together, traced, and read back test by test.
use super::*;
use cjin_cases::TestKind;
use cjin_execution::{begin, execute, Command};

impl Swift<'_> {
    /// Runs `cases`, all of one file, with one `swift test --skip-build` and one exact `--filter` per test, and reads
    /// each test's end from XCTest's lines and Swift Testing's xUnit file. A result records the files the test target
    /// is built from (its group). A test with no end in the output is unknown (the run is retried test by test); a
    /// skipped test is an error, never a pass.
    pub(crate) fn trace(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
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
        let target = package.test_target_of(&file).ok_or_else(|| RunError::unknown(&case.id))?.name.clone();
        self.build(runner, &package, &target).map_err(|e| format!("4:{e}"))?;
        let started = begin(ctx);
        std::fs::create_dir_all(ctx.state).map_err(|e| format!("4:cannot prepare a swift run: {e}"))?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let xunit = ctx.state.join(format!("swift-{}-{n}.xml", std::process::id()));
        let testing_xml = ctx.state.join(format!("swift-{}-{n}-swift-testing.xml", std::process::id()));
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        let mut args = vec!["test".to_string(), "--skip-build".into(), "--disable-sandbox".into(), "--test-product".into(), target.clone()];
        for id in &ids {
            args.extend(["--filter".to_string(), filter(id)]);
        }
        args.extend(["--xunit-output".to_string(), xunit.to_string_lossy().into_owned()]);
        let covered = self.covered(&package, &target);
        let command = Command {
            program: self.swift(Some(runner)), cases: cases.len(), args, cwd: ctx.evaluator.top().join(&package.root),
            env: self.developer_dir(), rows: Vec::new(), graph: Some((format!("swift:{}", package.closure(&target).iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join("+")), covered)),
        };
        let mut code = None;
        let run = execute(ctx, case, started, command, |trace| {
            code = trace.code;
            Ok(())
        });
        let xml = std::fs::read_to_string(&testing_xml).unwrap_or_default();
        for path in [&xunit, &testing_xml] {
            let _ = std::fs::remove_file(path);
        }
        let run = run?;
        if run.outcome == "error" && code.is_none() {
            return if cases.len() == 1 { Ok(vec![run]) } else { Err(RunError::unknown(&case.id)) };
        }
        let mut ended = xctest(&run.output);
        ended.extend(testing(&xml));
        let found: Vec<Option<&(String, f64)>> = ids.iter().map(|id| ended.get(id)).collect();
        if found.iter().any(Option::is_none) {
            return Err(RunError::unknown(&cases[found.iter().position(Option::is_none).unwrap_or(0)].id));
        }
        let failed = found.iter().flatten().any(|(outcome, _)| outcome != "pass");
        if code != Some(0) && !failed {
            if cases.len() > 1 {
                return Err(RunError::unknown(&case.id));
            }
            let why = format!("swift test exited with {code:?} though the test passed");
            return Ok(vec![TestRun { outcome: "error".into(), why, ..run }]);
        }
        let own: f64 = found.iter().flatten().map(|(_, s)| s).sum();
        let overhead = (run.duration_ms - (own * 1000.0) as i64).max(0) / cases.len() as i64;
        Ok(found.into_iter().flatten().map(|(outcome, seconds)| {
            let (outcome, why) = match outcome.as_str() {
                "skipped" => ("error".to_string(), "the test was skipped when run, so it proves nothing".to_string()),
                other => (other.to_string(), String::new()),
            };
            TestRun { outcome, why, duration_ms: overhead + (seconds * 1000.0) as i64, ..run.clone() }
        }).collect())
    }
}
