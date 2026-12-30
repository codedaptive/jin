// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Runners, World};
use cjin_report::{BoundLeft, LateFault, Report, StopKind};
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, Runner, TestRun};
use stand_ins::Repo;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

struct Faulting<'a> {
    inner: &'a dyn Runners,
    fault: MetFault,
}

impl Runners for Faulting<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" { self } else { self.inner.runner(kind) }
    }
    fn prebuild(&self, roots: &[String]) { self.inner.prebuild(roots); }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        self.inner.prepare(cases, jobs)
    }
    fn finish(&self) { self.inner.finish(); }
    fn notes(&self) -> Vec<String> { self.inner.notes() }
}

impl Runner for Faulting<'_> {
    fn tool_versions(&self, config: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner("pytest").tool_versions(config, root)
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
    fn faults_left(&self) -> Vec<MetFault> { vec![self.fault.clone()] }
}

macro_rules! before_listing {
    ($($name:ident: $zone:expr, $full:expr, [$($root:expr),* $(,)?], $no_roots_line:expr, $not_yet_known:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if std::env::var_os("CJIN_BOUND_LEFT_FACT_CHILD").is_none() {
                let output = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", stringify!($name), "--nocapture"])
                    .env("CJIN_BOUND_LEFT_FACT_CHILD", "1").output().unwrap();
                assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
                return;
            }
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.bound_on_left_out = Some(Instant::now());
            let (report, result) = repo.prove("zut", $zone, false, $full);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(repo.listed.lock().unwrap().is_empty(), "{}", report.text());
            assert_eq!(report.bound_left, BoundLeft { roots: vec![$($root.into()),*], tests: vec![] }, "{}", report.text());
            if $no_roots_line {
                assert!(!report.text().contains("roots not listed"), "{}", report.text());
            }
            if $not_yet_known {
                assert!(report.shown_refusal().is_none(), "{}", report.text());
                assert!(report.shown_findings().any(|line| line.contains("how many tests are left is not yet known")), "{}", report.text());
                assert_eq!(report.exit, 4, "{}", report.text());
            } else {
                assert!(!report.text().contains("how many tests are left is not yet known"), "{}", report.text());
            }
        })+
    };
}

before_listing! {
    zone_bound_during_wait: Some("a"), false, ["py:a", "rs:a"], false, false,
    full_bound_during_wait_before_git: None, true, [], true, true,
}

#[test]
fn git_cut_before_git_names_the_change() {
    if std::env::var_os("CJIN_BOUND_LEFT_FACT_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "git_cut_before_git_names_the_change", "--nocapture"])
            .env("CJIN_BOUND_LEFT_FACT_CHILD", "1").output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.git_fails.insert("file_states", cjin_runner::RunFault::Stopped(
        cjin_runner::StopKind::Bound, cjin_runner::stopped_text("git ls-files", Duration::ZERO, true, ""),
    ));
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(600));
    let fault = MetFault::new("pytest", "list", "wait failed", "wait-error", cjin_runner::deadline().unwrap() + Duration::from_secs(1));
    repo.with_world(|world| {
        let runners = Faulting { inner: world.runners, fault: fault.clone() };
        let world = World { runners: &runners, ..*world };
        let ask = Ask {
            level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), full: false, plan: false,
            jobs: 1, include_ignored: false, default_base: DefaultBase::None, because: "".into(),
        };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        assert!(result.is_ok(), "{result:?}: {}", report.text());
        assert!(report.shown_refusal().is_none(), "{}", report.text());
        assert!(report.shown_findings().any(|line| line.contains("how many tests are left is not yet known")), "{}", report.text());
        assert!(!report.shown_findings().any(|line| line.contains("roots not listed")), "{}", report.text());
        assert_eq!(report.exit, 4, "{}", report.text());
        assert_eq!(report.bound_left, BoundLeft::default(), "{}", report.text());
        assert_eq!(report.late_faults, vec![LateFault { fault: fault.fault.clone(), met: fault.met }], "{}", report.text());
        assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
        assert!(!report.text().contains("the wait for Ting was cut"), "{}", report.text());
    });
}

#[test]
fn zone_git_cut_names_zone_roots() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.git_fails.insert("file_states", cjin_runner::RunFault::Stopped(
        cjin_runner::StopKind::Bound, cjin_runner::stopped_text("git ls-files", Duration::ZERO, true, ""),
    ));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(report.bound_left, BoundLeft { roots: vec!["py:a".into(), "rs:a".into()], tests: vec![] }, "{}", report.text());
    assert!(report.shown_refusal().is_none(), "{}", report.text());
    assert!(report.shown_findings().any(|line| line.contains(cjin_runner::BOUND_STOP) && line.contains("roots not listed: py:a, rs:a")), "{}", report.text());
    assert!(!report.text().contains("how many tests are left is not yet known"), "{}", report.text());
}

#[test]
fn bound_after_git_names_only_changed_zone_roots() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "a/other".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.bounded_listings.push("py:a".into());
    let (report, result) = repo.prove("zut", None, false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
    assert_eq!(report.bound_left, BoundLeft {
        roots: vec!["py:a".into(), "py:a/other".into()], tests: vec![],
    }, "{}", report.text());
}

#[test]
fn failed_listing_without_bound_leaves_fact_empty() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.broken.push("py:a".into());
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(report.text().contains("a does not compile"), "{}", report.text());
    assert_eq!(report.bound_left, BoundLeft::default());
}

#[test]
fn unfit_batch_before_the_bound_ends_passed_over_and_names_its_tests() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:b/test_b.py::test_b");
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.budget = Some(1);
    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.launched, 1, "{text}");
    assert_eq!(report.bound_left, BoundLeft { roots: vec![], tests: vec!["py:b/test_b.py::test_b".into()] }, "{text}");
    assert!(report.stop_kind.contains(&StopKind::PassedOver), "{text}");
    assert!(!report.stop_kind.contains(&StopKind::Bound), "{text}");
    let line = report.stop_line.as_deref().unwrap_or("");
    assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
    assert!(line.contains("tests left:") && line.contains("py:b/test_b.py::test_b"), "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("the time left did not fit the tests left")), "{text}");
    assert!(!text.contains("the bound passed"), "{text}");
}
