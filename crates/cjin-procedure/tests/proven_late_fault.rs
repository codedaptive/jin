// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Runners, World};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, TestRun};
use cjin_store::{Observations, SavedRun};
use stand_ins::{id, Repo};
use std::path::Path;

struct SignalOnFault<'a> {
    inner: &'a dyn Runners,
}

impl Runners for SignalOnFault<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" { self } else { self.inner.runner(kind) }
    }
}

impl Runner for SignalOnFault<'_> {
    fn file_of(&self, _: &TestCase) -> Result<String, RunFault> {
        cjin_runner::request_stop();
        Err(RunFault::Failed("4:placement failed\ntool fault: git; slower path: retry".into()))
    }
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.inner.runner("pytest").list(config, root)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.inner.runner("pytest").run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner("pytest").tool_versions(config, root)
    }
}

const TOLD: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_PROVEN_TOLD_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_PROVEN_TOLD_CHILD", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    true
}

#[test]
fn proven_fault_met_after_signal_is_late() {
    if ran_in_child("proven_fault_met_after_signal_is_late") {
        return;
    }
    let mut repo = Repo::new();
    repo.reaches.clear();
    let test = id("a/test_one.py");
    repo.outcomes.remove(&test);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "error", output: "error", caller: "prove", reason: None, group: None,
    }).unwrap();
    let (report, result) = repo.with_world(|world| {
        let runners = SignalOnFault { inner: world.runners };
        let world = World { runners: &runners, ..*world };
        let mut report = Report::default();
        let result = cjin_procedure::proven(&world, "zut", Some("a"), &mut report);
        (report, result)
    });
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "git"), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(TOLD), "{text}");
    assert_eq!(text.lines().last(), Some(TOLD), "{text}");
    assert!(stand_ins::in_order(&text, &["tool fault: git; slower path: retry", TOLD]), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("the bound passed")), "{text}");
}

#[test]
fn proven_missing_before_later_signal_remains_not_proven() {
    if ran_in_child("proven_missing_before_later_signal_remains_not_proven") {
        return;
    }
    let mut repo = Repo::new();
    repo.reaches.clear();
    let test = id("b/test_b.py");
    repo.outcomes.remove(&test);
    let (first, result) = repo.prove("zut", Some("b"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.store.save_run(&SavedRun {
        test: &test, key: "held", rows: &[Row::new(WT, "b/test_b.py", &repo.states["b/test_b.py"])],
        duration_ms: 1, platform: "test", outcome: "error", output: "error", caller: "prove", reason: None, group: None,
    }).unwrap();
    let (report, result) = repo.with_world(|world| {
        let runners = SignalOnFault { inner: world.runners };
        let world = World { runners: &runners, ..*world };
        let mut report = Report::default();
        let result = cjin_procedure::proven(&world, "zut", None, &mut report);
        (report, result)
    });
    let text = report.text();
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 1, "{text}");
    let stop = report.stop_line.as_deref().unwrap_or_default();
    assert!(stop.starts_with("not proven: zone:a "), "{text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == told).count(), 1, "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    assert!(stand_ins::in_order(&text, &[told, stop]), "{text}");
    assert!(text.lines().filter(|line| line.starts_with(told)).all(|line| !line.contains("Repeat the same command.")), "{text}");
}

#[test]
fn proven_told_without_fault_ends_on_told_line() {
    if ran_in_child("proven_told_without_fault_ends_on_told_line") {
        return;
    }
    let repo = Repo::new();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_runner::request_stop();
    let (report, result) = repo.proven("zut", Some("a"));
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(report.faults.is_empty(), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(TOLD), "{text}");
    assert_eq!(text.lines().last(), Some(TOLD), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("the bound passed")), "{text}");
}
