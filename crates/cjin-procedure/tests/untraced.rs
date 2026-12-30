// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, Runners, World};
use cjin_report::{Report, SlowerPath, SlowerReason};
use cjin_runner::{Chain, Discovery, Ending, ListingError, RunError, RunFault, Runner, TestRun};
use stand_ins::{id, Repo};
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn slower_path_run_case(files: &[&str], tracer_fault: bool) {
    let mut repo = Repo::new();
    for file in files {
        repo.errors.insert(id(file), RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault, unkept: None,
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
    fault: Mutex<Vec<cjin_runner::MetFault>>,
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
        std::mem::take(&mut *self.fault.lock().unwrap())
    }
}

fn no_temp_folder_case(files: &[&str], result_came_back: bool, two_faults: bool) {
    let mut repo = Repo::new();
    for file in files {
        repo.errors.insert(id(file), RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault: false, unkept: None,
            retry_on_change: None, reads: vec![],
        }));
    }
    let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"));
    let mut faults = vec![cjin_runner::MetFault { fault, cause, met: Instant::now() }];
    if two_faults {
        let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
            std::path::Path::new("/tmp/y"), &std::io::Error::other("Not a directory"));
        faults.push(cjin_runner::MetFault { fault, cause, met: Instant::now() });
    }
    repo.with_world(|world| {
        let runners = Faulting { inner: world.runners, fault: Mutex::new(faults) };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report, &|| Duration::from_secs(23));
        for file in files {
            assert!(report.pending.iter().any(|(case, _)| case.id == id(file)), "{file}");
        }
        let cause = "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory";
        let fault = cjin_cases::ToolFault::new(
            "no-temp-folder", "The same command once the temporary folder is one Jin can write");
        if result_came_back {
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.ran.len(), 1, "{}", report.text());
            assert_eq!(report.exit, 4, "{files:?}");
            assert_eq!(report.faults, vec![fault], "{files:?}");
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == cause).count(), 1, "{:?}", report.findings);
            assert_eq!(report.findings.last().map(String::as_str), Some(cause), "{:?}", report.findings);
            assert_eq!(report.text().lines().last(), Some(
                "tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write"));
        } else {
            let Err(RunFault::Failed(text)) = result else { panic!("result: {result:?}; {}", report.text()) };
            assert!(report.ran.is_empty(), "{}", report.text());
            assert_eq!(cjin_cases::ToolFault::from_text(&text), Some(fault), "{files:?}");
            assert_eq!(cjin_cases::ToolFault::cause(&text).as_deref(), Some(cause));
            assert!(report.faults.is_empty(), "{files:?}");
            assert!(!report.findings.iter().any(|line| line.contains("scratch home")), "{:?}", report.findings);
        }
        assert!(report.late_faults.is_empty(), "{files:?}");
        assert!(report.slower_paths.is_empty(), "{files:?}");
        assert!(!report.text().contains("tracer"), "{}", report.text());
    });
}

macro_rules! no_temp_folder_rows {
    ($($name:ident: ($files:expr, $result_came_back:literal, $two_faults:literal)),+ $(,)?) => {
        $(#[test] fn $name() { no_temp_folder_case($files, $result_came_back, $two_faults); })+
    };
}

no_temp_folder_rows! {
    no_temp_folder_alone_when_the_tracer_was_never_reached: (&["a/test_one.py"], true, false),
    no_temp_folder_names_no_tracer_fault_when_no_test_started: (&["a/test_one.py", "a/test_three.py"], false, false),
    two_no_temp_folder_faults_carry_only_the_first_cause: (&["a/test_one.py", "a/test_three.py"], false, true),
}

struct ListingPending(Vec<String>);

impl Runners for ListingPending {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for ListingPending {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Err(ListingError::Pending { message: "listing pending".into(), tracer_reason: Some("listing pending".into()), tests: self.0.clone(), stop: None, faults: vec![], unkept: None })
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        Err(RunError::from(Ending::Pending {
            message: "run pending".into(), fault: None, tracer_fault: false, unkept: None,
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
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report, &|| Duration::from_secs(29));
        result.unwrap();
        assert!(report.faults.is_empty());
        assert_ne!(report.exit, 4);
        assert_eq!(report.slower_paths, [SlowerPath {
            reason: SlowerReason::Untraced, met: Duration::from_secs(29),
        }], "untraced listing");
    });
}

struct ListingFails(ListingError);

impl Runners for ListingFails {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for ListingFails {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> { Err(self.0.clone()) }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { Ok(Vec::new()) }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
}

fn slower_path_untraced_root_case(stop: Option<cjin_runner::StopKind>, changed: Option<&str>) {
    let fault = cjin_runner::MetFault::new("pytest", "collect", "failed", "tool-missing", Instant::now());
    let listing = ListingFails(ListingError::Pending {
        message: "a/x.py changed while Listing a ran; tests left: py:a/test_one.py::test_one (1).".into(),
        tracer_reason: Some("trace lost".into()), tests: vec![id("a/test_one.py")], stop, faults: vec![fault],
        unkept: changed.map(|path| cjin_runner::Unkept::Changed(path.into())),
    });
    let repo = Repo::new();
    repo.with_world(|world| {
        let world = World { runners: &listing, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let _ = cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report, &|| Duration::from_secs(31));
        assert_eq!(report.slower_paths, [SlowerPath {
            reason: SlowerReason::Untraced, met: Duration::from_secs(31),
        }], "{}", report.text());
    });
}

macro_rules! slower_path_untraced_root_rows {
    ($($name:ident: ($stop:expr, $changed:expr)),+ $(,)?) => {
        $(#[test] fn $name() { slower_path_untraced_root_case($stop, $changed); })+
    };
}

slower_path_untraced_root_rows! {
    slower_path_untraced_stopped_listing: (Some(cjin_runner::StopKind::Ended), None),
    slower_path_untraced_listing_not_kept: (None, Some("a/x.py")),
}

#[test]
fn a_faults_left_no_temp_folder_during_a_listing_is_the_carried_ending() {
    let repo = Repo::new();
    let (fault, cause) = cjin_cases::ToolFault::no_temp_folder(
        std::path::Path::new("/tmp/x"), &std::io::Error::other("Not a directory"));
    let fault = cjin_runner::MetFault { fault, cause, met: Instant::now() };
    repo.with_world(|world| {
        let listing = ListingPending(vec![id("a/test_one.py")]);
        let runners = Faulting { inner: &listing, fault: Mutex::new(vec![fault]) };
        let world = World { runners: &runners, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), full: true, jobs: 1, ..Default::default() };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(&world, &repo.store, None, &ask, &mut report, &|| Duration::from_secs(29));
        let Err(RunFault::Failed(fault_text)) = result else { panic!("result: {result:?}; {}", report.text()) };
        assert_eq!(cjin_cases::ToolFault::from_text(&fault_text), Some(cjin_cases::ToolFault::new(
            "no-temp-folder", "The same command once the temporary folder is one Jin can write")));
        assert_eq!(cjin_cases::ToolFault::cause(&fault_text).as_deref(), Some(
            "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory"));
        let text = report.text();
        assert!(report.ran.is_empty(), "{text}");
        assert!(report.faults.is_empty(), "{text}");
        assert!(report.late_faults.is_empty(), "{text}");
        assert!(!report.findings.iter().any(|line| line.contains("scratch home")), "{text}");
        assert_eq!(report.slower_paths, [SlowerPath {
            reason: SlowerReason::Untraced, met: Duration::from_secs(29),
        }], "{text}");
        assert!(text.lines().any(|line| line.contains("py:a: listing pending")), "{text}");
    });
}
