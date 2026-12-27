// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, Runners, World};
use cjin_report::{Report, SlowerPath, SlowerReason};
use cjin_runner::{Chain, Discovery, Ending, ListingError, RunError, Runner, TestRun};
use stand_ins::{id, Repo};
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn slower_path_run_case(files: &[&str], tracer_fault: bool) {
    let mut repo = Repo::new();
    for file in files {
        repo.errors.insert(id(file), RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault, changed: None,
            retry_on_change: None, reads: vec![],
        }));
    }
    let clock = AtomicU64::new(23);
    let (report, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    assert_eq!(report.pending.len(), files.len(), "{files:?}");
    assert!(report.faults.is_empty(), "{files:?}");
    assert_ne!(report.exit, 4, "{files:?}");
    let expected = if tracer_fault { vec![SlowerPath {
        reason: SlowerReason::Untraced, met: Duration::from_secs(23),
    }] } else { vec![] };
    assert_eq!(report.slower_paths, expected, "{files:?} tracer_fault={tracer_fault}");
}

macro_rules! slower_path_run_rows {
    ($($name:ident: ($files:expr, $fault:literal)),+ $(,)?) => {
        $(#[test] fn $name() { slower_path_run_case($files, $fault); })+
    };
}

slower_path_run_rows! {
    slower_path_untraced_one_run: (&["a/test_one.py"], true),
    slower_path_untraced_two_runs: (&["a/test_one.py", "a/test_three.py"], true),
    slower_path_untraced_false: (&["a/test_one.py"], false),
}

struct Faulting<'a> {
    inner: &'a dyn Runners,
    fault: Mutex<Option<cjin_runner::MetFault>>,
}

impl Runners for Faulting<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" { self } else { self.inner.runner(kind) }
    }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<std::collections::BTreeSet<String>, RunError> {
        self.inner.prepare(cases, jobs)
    }
}

impl Runner for Faulting<'_> {
    fn tool_versions(&self, config: &RunnerConfig, root: &std::path::Path) -> Option<Vec<(String, String)>> {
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
    fn faults_left(&self) -> Vec<cjin_runner::MetFault> {
        self.fault.lock().unwrap().take().into_iter().collect()
    }
}

fn no_temp_folder_case(files: &[&str]) {
    let mut repo = Repo::new();
    for file in files {
        repo.errors.insert(id(file), RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault: false, changed: None,
            retry_on_change: None, reads: vec![],
        }));
    }
    let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"));
    let fault = cjin_runner::MetFault { fault, cause, met: Instant::now() };
    repo.with_world(|world| {
        let runners = Faulting { inner: world.runners, fault: Mutex::new(Some(fault)) };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &ask, &mut report, &|| Duration::from_secs(23));
        result.unwrap();
        for file in files {
            assert!(report.pending.iter().any(|(case, _)| case.id == id(file)), "{file}");
        }
        assert_eq!(report.exit, 4, "{files:?}");
        assert_eq!(report.faults, vec![cjin_cases::ToolFault::new(
            "no-temp-folder", "The same command once the temporary folder is one Jin can write")], "{files:?}");
        assert!(report.late_faults.is_empty(), "{files:?}");
        assert!(report.slower_paths.is_empty(), "{files:?}");
        let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory";
        assert_eq!(report.findings.iter().filter(|line| line.as_str() == cause).count(), 1, "{:?}", report.findings);
        assert_eq!(report.findings.last().map(String::as_str), Some(cause), "{:?}", report.findings);
        let text = report.text();
        assert!(!text.lines().any(|line| line.contains("tracer")), "{text}");
        assert_eq!(text.lines().last(), Some(
            "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write"));
    });
}

macro_rules! no_temp_folder_rows {
    ($($name:ident: $files:expr),+ $(,)?) => {
        $(#[test] fn $name() { no_temp_folder_case($files); })+
    };
}

no_temp_folder_rows! {
    no_temp_folder_alone_when_the_tracer_was_never_reached: &["a/test_one.py"],
    no_temp_folder_names_no_tracer_fault_when_no_test_started: &["a/test_one.py", "a/test_three.py"],
}

struct ListingPending(Vec<String>);

impl Runners for ListingPending {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for ListingPending {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Err(ListingError::Pending { message: "listing pending".into(), tracer_fault: true, tests: self.0.clone(), stop: None, fault: None, changed: None })
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        Err(RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault: false, changed: None,
            retry_on_change: None, reads: vec![],
        }))
    }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

#[test]
fn untraced_slower_path_survives_a_placement_restart() {
    let mut repo = Repo::new();
    repo.untraced_once.push("py:a".into());
    repo.placement_error = Some(cjin_ting::TingError::TooOld("0.9".into()));
    let (report, result) = repo.prove_on_clock(&AtomicU64::new(29));
    result.unwrap();
    assert!(report.wide.is_none());
    assert!(report.slower_paths.contains(&SlowerPath {
        reason: SlowerReason::Untraced, met: Duration::from_secs(29),
    }));
    assert!(report.slower_paths.iter().any(|path| path.reason == SlowerReason::TingNotReady));
}

#[test]
fn slower_path_untraced_listing() {
    let repo = Repo::new();
    repo.with_world(|world| {
        let world = World { runners: &ListingPending(vec![]), ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &ask, &mut report, &|| Duration::from_secs(29));
        result.unwrap();
        assert!(report.faults.is_empty());
        assert_ne!(report.exit, 4);
        assert_eq!(report.slower_paths, [SlowerPath {
            reason: SlowerReason::Untraced, met: Duration::from_secs(29),
        }], "untraced listing");
    });
}

#[test]
fn no_temp_folder_keeps_the_tracer_fault_of_a_listing_that_handed_back_tests() {
    let repo = Repo::new();
    let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"));
    let fault = cjin_runner::MetFault { fault, cause, met: Instant::now() };
    repo.with_world(|world| {
        let listing = ListingPending(vec![id("a/test_one.py")]);
        let runners = Faulting { inner: &listing, fault: Mutex::new(Some(fault)) };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &ask, &mut report, &|| Duration::from_secs(29));
        result.unwrap();
        let text = report.text();
        assert_eq!(report.exit, 4, "{text}");
        assert_eq!(report.faults, vec![cjin_cases::ToolFault::new(
            "no-temp-folder", "The same command once the temporary folder is one Jin can write")], "{text}");
        assert_eq!(report.slower_paths, [SlowerPath {
            reason: SlowerReason::Untraced, met: Duration::from_secs(29),
        }], "{text}");
        assert!(text.lines().any(|line| line.contains("py:a: listing pending")), "{text}");
        assert_eq!(text.lines().last(), Some(
            "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write"), "{text}");
    });
}
