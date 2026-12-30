// codechi:test zut
use crate::context::unresolved_tests::unresolved;
use crate::prove::{bound::Bound, ProveArgs};
use crate::store_call::StoreCall;
use cjin_cases::{TestCase, TestKind};
use cjin_procedure::Proved;
use cjin_report::{Ran, Report};
use cjin_runner::{RunFault, StopKind};
use cjin_rows::Row;
use cjin_store::*;
use std::{collections::{BTreeMap, BTreeSet, HashMap}, path::Path, time::{Duration, Instant}};
use store_memory::Memory;

struct WriteFails;

impl Store for WriteFails {
    fn set_aside(&self) -> Option<SetAside> { None }
    fn first_commit(&self) -> Result<FirstCommit, String> { unreachable!() }
}
impl Receipts for WriteFails {
    fn save_receipt(&self, _: &Receipt) -> Result<String, String> { unreachable!() }
    fn receipt(&self, _: &str) -> Result<Option<Receipt>, String> { unreachable!() }
    fn receipt_for(&self, _: &str, _: &str, _: &str) -> Result<Option<Receipt>, String> { unreachable!() }
    fn latest_receipt(&self, _: &str, _: &str) -> Result<Option<Receipt>, String> { unreachable!() }
    fn save_receipt_with_caller_env(&self, _: &Receipt, _: &CallerEnv) -> Result<String, String> { unreachable!() }
    fn caller_env_of_receipt(&self, _: &str) -> Result<Option<CallerEnv>, String> { unreachable!() }
    fn save_receipt_with_config(&self, _: &Receipt, _: &CallerEnv, _: &str) -> Result<String, String> { unreachable!() }
    fn config_digest_of_receipt(&self, _: &str) -> Result<Option<String>, String> { unreachable!() }
}
impl BuildReads for WriteFails {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> { unreachable!() }
    fn learn_program(&self, _: &str, _: &str) -> Result<(), String> { unreachable!() }
    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> { unreachable!() }
    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> { unreachable!() }
    fn build_writes(&self, _: &str) -> Result<Option<Vec<String>>, String> { unreachable!() }
    fn save_build_writes(&self, _: &str, _: &[String]) -> Result<(), String> { unreachable!() }
}
impl Observations for WriteFails {
    fn observations_of(&self, _: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> { unreachable!() }
    fn unsettled_among(&self, _: &[String]) -> Result<BTreeSet<String>, String> { unreachable!() }
    fn output_for(&self, _: &str) -> Result<Option<String>, String> { unreachable!() }
    fn observation_of(&self, _: &str) -> Result<Option<StoredObservation>, String> { unreachable!() }
    fn save_runs(&self, _: &[SavedRun], _: &[FileTime<'_>]) -> Result<Vec<String>, String> { unreachable!() }
    fn save_runs_made_with(&self, _: &[SavedRun], _: &str, _: &str, _: &[(String, String)], _: &[FileTime<'_>]) -> Result<Vec<String>, String> { unreachable!() }
    fn save_runs_replacing(&self, _: &[SavedRun], _: &str, _: &str, _: &[(String, String)], _: &[(String, Vec<String>)], _: &[String], _: &[FileTime<'_>]) -> Result<Vec<String>, String> { unreachable!() }
    fn clear_tests(&self, _: &[String]) -> Result<usize, String> { unreachable!() }
    fn forget_test(&self, _: &str, _: &[String], _: Option<&str>) -> Result<usize, String> { unreachable!() }
}
impl RegistrationIndex for WriteFails {
    fn registrations_of(&self, _: &[String]) -> Result<Registrations, String> { unreachable!() }
    fn rows_of(&self, _: &str, _: &str) -> Result<Vec<Row>, String> { unreachable!() }
    fn file_times_of(&self, _: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> { unreachable!() }
}
impl Paths for WriteFails {
    fn groups_of(&self, _: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> { unreachable!() }
    fn tests_for_paths(&self, _: &str, _: Option<&str>) -> Result<BTreeSet<(String, String)>, String> { unreachable!() }
    fn readers(&self, _: &str, _: &str) -> Result<BTreeSet<(String, String)>, String> { unreachable!() }
    fn built_from(&self, _: &str, _: &str, _: Option<&str>) -> Result<BTreeSet<(String, String)>, String> { unreachable!() }
}
impl Inventories for WriteFails {
    fn inventories_of(&self, _: &str) -> Result<Vec<StoredInventory>, String> { unreachable!() }
    fn save_inventory_needing(&self, _: &str, _: &str, _: &[Row], _: &[String], _: &[String], _: Option<&BTreeMap<String, String>>, _: &[(String, String)]) -> Result<(), String> { unreachable!() }
    fn save_failed_inventory(&self, _: &str, _: &str, _: &[Row], _: &str) -> Result<(), String> { unreachable!() }
}
impl History for WriteFails {
    fn save_findings(&self, _: &[Finding]) -> Result<(), String> { Err("disk gone".into()) }
    fn pending_of(&self, _: &[String]) -> Result<PendingTests, String> { unreachable!() }
    fn save_pending(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> { unreachable!() }
    fn clear_pending(&self, _: &[&str]) -> Result<(), String> { unreachable!() }
    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> { unreachable!() }
    fn save_invocation(&self, _: &Invocation) -> Result<(), String> { unreachable!() }
    fn findings(&self) -> Result<Vec<(String, String)>, String> { unreachable!() }
    fn start_call(&self, _: &CallStart) -> Result<(), String> { unreachable!() }
    fn close_call(&self, _: Option<&Holder>) -> Result<(), String> { unreachable!() }
    fn hold_answered(&self, _: &[String], _: &[String], _: &[(String, String)]) -> Result<(), String> { unreachable!() }
    fn prune(&self, _: &Prune) -> Result<(), String> { unreachable!() }
    fn prune_all(&self, _: &Prune) -> Result<Pruned, String> { unreachable!() }
    fn read_budget_passed(&self) -> bool { unreachable!() }
    fn read_window(&self, _: Duration) -> bool { unreachable!() }
    fn prune_after_stop(&self, _: &Prune) -> Result<(), String> { unreachable!() }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { unreachable!() }
    fn unread_calls(&self) -> Vec<Unread> { unreachable!() }
}

fn slow_run() -> Ran {
    Ran {
        case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
        outcome: "pass".into(), reason: None, why_error: String::new(), seconds: Some(6.0), result_id: String::new(),
        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(6000), file_duration_ms: None,
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
        evidence: Default::default(), tests_left: vec![], staged_run: None,
    }
}

#[test]
fn ended_feedback() {
    let mut failed = Vec::new();
    for (row, words, unusable, ran, first, error, stored, feedback, suffix, size, reasons) in [
        ("tool fault", vec!["--level", "zut"], false, true, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), Some(("slow", "inefficient tests detected: 1 tests took over 5 s: py:t (6.0 s).")), true, None, None, 0),
        ("full reason on stop", vec!["--level", "zut", "--full", "--because", "reason here"], false, false, false,
            RunFault::Stopped(StopKind::Ended, "stopped".into()), Some(("full run", "reason here")), false, None, None, 1),
        ("full reason before the size line", vec!["--level", "zut", "--full", "--because", "reason here"], false, false, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), Some(("full run", "reason here")), false, None, None, 1),
        ("full reason after the size line", vec!["--level", "zut", "--full", "--because", "reason here"], false, false, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), Some(("full run", "reason here")), false, None,
            Some("size: this proof runs 1 test, ... full run: reason here."), 0),
        ("unusable store", vec!["--level", "zut"], true, true, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), None, true, None, None, 0),
        ("write fails", vec!["--level", "zut"], false, true, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), None, true, None, None, 0),
        ("empty write on a failing store", vec!["--level", "zut"], false, false, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), None, false, None, None, 0),
        ("first launch", vec!["--level", "zut"], false, true, true,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), None, true, Some("; 2 test runs started in this invocation."), None, 0),
        ("bound without saved progress", vec!["--level", "zut"], false, false, true,
            RunFault::Stopped(StopKind::Bound, "bound".into()), None, false, Some("after the start."), None, 0),
        ("plan", vec!["--level", "zut", "--plan"], false, true, false,
            RunFault::Failed("4:tool fault: git; slower path: g".into()), None, false, None, None, 0),
    ] {
        let checked = std::panic::catch_unwind(|| {
        let args = ProveArgs::parse(&words.into_iter().map(String::from).collect::<Vec<_>>()).unwrap();
        let bound = Bound::new(None, Instant::now()).with_stop(|| false);
        let call = StoreCall::new();
        if unusable { call.missing("disk unavailable"); }
        let db = Memory::default();
        let mut report = Report {
            exit: 4, ran: if ran { vec![slow_run()] } else { vec![] }, size: size.map(str::to_owned), ..Report::default()
        };
        let selected: &dyn Store = if row == "write fails" || row == "empty write on a failing store" { &WriteFails } else { &db };
        let mut ctx = unresolved(Path::new("/no-such-state/jin"));
        ctx.config.feedback.recommendations = false;
        super::ended_feedback(&args, &bound, first.then_some(bound.started), &mut report, &ctx, selected, &call,
            &Proved { launched: if first { 2 } else { 0 }, ..Proved::default() }, &error);
        assert_eq!(!report.feedback.is_empty(), feedback, "{row}");
        assert_eq!(report.findings.iter().filter(|line| *line == "full run: reason here").count(), reasons, "{row}");
        if row == "full reason before the size line" { assert_eq!(report.findings, ["full run: reason here"], "{row}"); }
        if row == "empty write on a failing store" { assert!(report.findings.is_empty(), "{row}: {:?}", report.findings); }
        let findings = db.findings().unwrap();
        if let Some((kind, message)) = stored {
            assert!(findings.iter().any(|finding| finding.0 == kind && finding.1 == message), "{row}: {findings:?}");
        } else if !ran || unusable || args.plan {
            assert!(findings.is_empty(), "{row}: {findings:?}");
        }
        if unusable { assert!(report.findings.is_empty(), "{row}: {:?}", report.findings); }
        if row == "write fails" {
            assert_eq!(report.findings, ["call not closed: disk gone"], "{row}");
            assert_eq!(report.exit, 4, "{row}");
        }
        if let Some(suffix) = suffix {
            assert!(report.findings.iter().any(|line| line.starts_with("the first test was launched") && line.ends_with(suffix)),
                "{row}: {:?}", report.findings);
        }
        });
        if checked.is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
