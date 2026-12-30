// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, Runners, World};
use cjin_report::Report;
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, Runner, TestRun};
use cjin_store::Receipts;
use stand_ins::Repo;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct Changing<'a> {
    inner: &'a dyn Runners,
    calls: AtomicUsize,
    tests: Vec<String>,
    fault: Option<MetFault>,
    told: bool,
}

impl Runners for Changing<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        self.inner.prepare(cases, jobs)
    }
}

impl Runner for Changing<'_> {
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if root == "a" && self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            if self.told { cjin_runner::request_stop(); }
            return Err(ListingError::Pending {
                message: if self.tests.is_empty() {
                    "a/x.py changed while a's listing was built; a is not listed, and how many tests are left is not yet known.".into()
                } else {
                    "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into()
                },
                tracer_reason: None, tests: self.tests.clone(), stop: None, faults: self.fault.iter().cloned().collect(),
                unkept: Some(cjin_runner::Unkept::Changed("a/x.py".into())),
            });
        }
        self.inner.runner(&config.kind).list(config, root)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.inner.runner("pytest").run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner(&config.kind).tool_versions(config, root)
    }
}

fn check_listing_unkept(name: &str, known: bool, retry: bool, faulted: bool, unlisted: usize, blocked: &str) {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    let fault = faulted.then(|| MetFault::new("pytest", "list", "wait failed", "wait-error", Instant::now()));
    repo.with_world(|world| {
        let runners = Changing {
            inner: world.runners, calls: AtomicUsize::new(0),
            tests: if known { vec!["py:a/test_one.py::test_one".into()] } else { vec![] },
            fault, told: false,
        };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zit".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
            full: false, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        let text = report.text();
        assert_eq!(report.exit, 5, "{name}: {result:?}; {text}");
        let line = if known {
            "py:a: a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1)."
        } else {
            "py:a: a/x.py changed while a's listing was built; a is not listed, and how many tests are left is not yet known."
        };
        assert_eq!(report.unkept_line.as_deref(), Some(line), "{name}: {text}");
        assert!(!report.findings.iter().any(|finding| finding.contains("listing") && finding.contains("failed")), "{name}: {text}");
        assert!(!report.pending.iter().any(|(case, _)| case.id.starts_with("py:a/")), "{name}: {text}");
        assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{name}: {text}");
        if !faulted {
            assert!(report.not_run.iter().any(|line| line.contains(blocked)), "{name}: {text}");
            assert_eq!(report.not_run.iter().filter(|line| line.contains("1 could not be listed")).count(), unlisted, "{name}: {text}");
        }
        if faulted {
            let unkept = report.findings.iter().position(|finding| finding == line).unwrap();
            let cause = report.findings.iter().position(|finding| finding == "pytest: list: wait failed").unwrap();
            assert!(unkept < cause, "{name}: {text}");
        }
        if retry {
            assert_eq!(runners.calls.load(Ordering::SeqCst), 1, "{name}: {text}");
            let mut again = Report::default();
            let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut again);
            assert!(runners.calls.load(Ordering::SeqCst) >= 2, "{name}: {result:?}; {}", again.text());
        }
    });
}

macro_rules! rows {
    ($($name:ident: ($known:expr, $retry:expr, $faulted:expr, $unlisted:expr, $blocked:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_listing_unkept(stringify!($name), $known, $retry, $faulted, $unlisted, $blocked); })+
    };
}

#[test]
fn unkept_before_told_stop() {
    if !stand_ins::told_row_in_child("unkept_before_told_stop", "unkept_before_told_stop") { return; }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.with_world(|world| {
        let runners = Changing { inner: world.runners, calls: AtomicUsize::new(0), tests: vec![], fault: None, told: true };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), base: "HEAD".into(), commit: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        let text = report.text();
        let unkept = "py:a: a/x.py changed while a's listing was built; a is not listed, and how many tests are left is not yet known.";
        assert!(result.is_ok(), "{result:?}: {text}");
        assert_eq!(report.exit, 5, "{text}");
        assert_eq!(text.matches(unkept).count(), 1, "{text}");
        assert!(text.lines().any(|line| line == format!("finding: {unkept}")), "{text}");
        let last = text.lines().last().unwrap_or("");
        assert!(last.starts_with("Jin was told to stop"), "{text}");
        assert_eq!(report.stop_line.as_deref(), Some(last), "{text}");
        assert!(stand_ins::in_order(&text, &[unkept, last]), "{text}");
    });
}

rows! {
    known_test: (true, false, false, 1, "zut did not hold in zone:a (1 could not be listed)"),
    empty_without_inventory: (false, false, false, 0, "zut did not hold in zone:a (the listing of py:a was not kept)"),
    relisted_on_next_prove: (true, true, false, 1, "zut did not hold in zone:a (1 could not be listed)"),
    own_ending_named_never_ranks: (true, false, true, 1, "zut did not hold in zone:a (1 could not be listed)"),
}
