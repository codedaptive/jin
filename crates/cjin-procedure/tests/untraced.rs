// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, Runners, World};
use cjin_report::{Report, SlowerPath, SlowerReason};
use cjin_runner::{Chain, Discovery, Ending, ListingError, RunError, Runner, TestRun};
use stand_ins::{id, Repo};
use std::sync::atomic::AtomicU64;
use std::time::Duration;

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

struct ListingPending;

impl Runners for ListingPending {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for ListingPending {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Err(ListingError::Pending { message: "listing pending".into(), tracer_fault: true, tests: vec![], stop: None, fault: None, changed: None })
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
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
        let world = World { runners: &ListingPending, ..*world };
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
