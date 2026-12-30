// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Runners, World};
use cjin_report::Report;
use cjin_rows::{Row, GROUP, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, TestRun};
use cjin_store::{Inventories, Observations, SavedRun};
use cjin_ting::TingError;
use stand_ins::{id, Repo};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

struct BoundAtPlacement<'a> {
    inner: &'a dyn Runners,
    clock: &'a AtomicU64,
}

impl Runners for BoundAtPlacement<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" { self } else { self.inner.runner(kind) }
    }
    fn prebuild(&self, roots: &[String]) { self.inner.prebuild(roots); }
}

impl Runner for BoundAtPlacement<'_> {
    fn ting_not_ready(&self) -> Option<TingError> {
        let error = self.inner.runner("pytest").ting_not_ready();
        if error.is_some() {
            cjin_runner::bound_invocation(Instant::now());
            self.clock.store(1, Ordering::SeqCst);
        }
        error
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
    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> { self.inner.runner("pytest").file_of(case) }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner("pytest").tool_versions(config, root)
    }
}

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_STORE_LATE_CUT_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_STORE_LATE_CUT_CHILD", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    true
}

fn repo_at_cut(slow: bool, cached: bool) -> Repo {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.edit("a/src.py", "2");
    if cached {
        repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")],
            std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_one.py".into())]).unwrap();
    }
    let members = [Row::new(WT, "a/src.py", "1")];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(GROUP, "inputs", "hash")], duration_ms: Some(1),
        platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: Some(("inputs", "hash", &members)),
    }, &[]).unwrap();
    repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
    repo.unusable_at = Some(("groups_of", "disk I/O error".into()));
    if slow {
        repo.reads_window.recovers = Some(false);
        repo.reads_window.usable_while_passed = true;
    }
    repo
}

fn prove_at_cut(repo: &Repo) -> (Report, cjin_procedure::Proved, Result<(), RunFault>) {
    repo.with_world(|world| {
        let clock = AtomicU64::new(0);
        let runners = BoundAtPlacement { inner: world.runners, clock: &clock };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
            include_ignored: false, plan: false, full: false, because: "asked".into(), jobs: 1,
            default_base: DefaultBase::None };
        let mut report = Report::default();
        let (proved, result) = cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report,
            &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
        (report, proved, result)
    })
}

#[test]
fn late_store_read_outside_placement_ends_no_progress() {
    if ran_in_child("late_store_read_outside_placement_ends_no_progress") { return; }
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let clock = std::sync::Arc::new(AtomicU64::new(0));
    repo.reads_window.bound_on_failure = Some(clock.clone());
    let (report, result) = repo.prove_picked_on_clock(&clock);
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{result:?}: {text}");
    assert_eq!(report.exit, 4, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "store not ready, nothing run: disk I/O error").count(), 1, "{text}");
    assert!(text.lines().any(|line| line.starts_with("tool fault: store-not-ready;")), "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: no-progress;")), "{text}");
}

#[test]
fn proven_store_read_after_signal_is_late() {
    if ran_in_child("proven_store_read_after_signal_is_late") { return; }
    let mut repo = Repo::new();
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    repo.reads_window.stop_on_failure = true;
    let (report, result) = repo.proven("zut", Some("a"));
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "store not ready, nothing run: disk I/O error").count(), 1, "{text}");
    assert!(text.lines().any(|line| line.starts_with("tool fault: store-not-ready;")), "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("Jin was told to stop;")), "{text}");
}

#[test]
fn late_read_without_progress_ends_no_progress() {
    if ran_in_child("late_read_without_progress_ends_no_progress") { return; }
    let repo = repo_at_cut(false, true);
    let (report, proved, result) = prove_at_cut(&repo);
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 0, "{text}");
    assert_eq!(report.exit, 4, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{text}");
    assert!(report.findings.iter().any(|line| line.contains("store not ready, nothing run: disk I/O error")), "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: no-progress;")), "{text}");
}

#[test]
fn late_read_after_saved_listing_ends_on_bound() {
    if ran_in_child("late_read_after_saved_listing_ends_on_bound") { return; }
    let repo = repo_at_cut(false, false);
    let (report, proved, result) = prove_at_cut(&repo);
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 1, "{text}");
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert_eq!(report.bound_left, cjin_report::BoundLeft {
        roots: vec![], tests: vec!["py:a/test_one.py::test_one".into()],
    }, "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "store-not-ready"), "{text}");
    let last = text.lines().last().unwrap_or("");
    assert!(last.starts_with("the bound passed"), "{text}");
    assert!(stand_ins::in_order(&text, &["tool fault: store-not-ready;", last]), "{text}");
    assert_eq!(report.stop_kept, Some(false), "{text}");
}

#[test]
fn slow_read_whose_window_ends_at_the_bound_is_a_late_store_fault() {
    if ran_in_child("slow_read_whose_window_ends_at_the_bound_is_a_late_store_fault") { return; }
    let repo = repo_at_cut(true, true);
    let (report, _, result) = prove_at_cut(&repo);
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{result:?}: {text}");
    assert_eq!(report.exit, 4, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(report.findings.iter().any(|line| line == "store not ready, nothing run: disk I/O error"), "{text}");
    assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
}
