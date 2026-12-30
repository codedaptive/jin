// codechi:test zut
use super::{decide, settle_deadline};
use crate::apply_watch_decision::apply_watch_decision;
use crate::queued_receipt::QueuedReceipt;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_discovery::{MissingStore, StagedListing};
use cjin_report::{Ran, Report};
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher};
use cjin_runner::RunFault;
use cjin_store::{CallKind, CallStart, History, Inventories, Observations, Receipt, RunSettlement, SavedRun, StagedRun,
    UnsettledListing, UnsettledListingOutcome, UnsettledRun};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(crate) fn run(start: Instant, test: &str, stage: &str) -> Ran {
    Ran {
        case: TestCase { id: test.into(), runner: "py".into(), kind: TestKind::Pytest { node: test.into() } },
        outcome: "pass".into(), why_error: String::new(), reason: None, seconds: None,
        result_id: format!("result-{test}"), output: String::new(), rows: Vec::new(), reads: Vec::new(),
        compiled: Default::default(), why: Vec::new(), duration_ms: None, file_duration_ms: None,
        started: UNIX_EPOCH + Duration::from_millis(30), started_monotonic: start,
        ended_at: UNIX_EPOCH + Duration::from_millis(37), ended_monotonic: start + Duration::from_millis(7),
        evidence: Default::default(),
        tests_left: Vec::new(), staged_run: Some(stage.into()),
    }
}

#[test]
fn settle_deadline_uses_the_last_end_even_when_runs_return_out_of_order() {
    let origin = Instant::now();
    let at = |ms| origin + Duration::from_millis(ms);
    let mut runs = [run(at(10), "a", "r1"), run(at(40), "b", "r2")];
    runs[0].ended_monotonic = at(70);
    runs[0].ended_at = UNIX_EPOCH + Duration::from_millis(20);
    runs[1].ended_monotonic = at(47);
    runs[1].ended_at = UNIX_EPOCH + Duration::from_millis(90);
    for (name, ran, listing, window, expected) in [
        ("nothing", &runs[..0], None, 1000, None),
        ("listing only", &runs[..0], Some(at(20)), 1000, Some(at(1020))),
        ("run last", &runs[..], Some(at(60)), 1000, Some(at(1070))),
        ("listing last", &runs[..], Some(at(80)), 1000, Some(at(1080))),
        ("no delay", &runs[..], None, 0, Some(at(70))),
    ] {
        assert_eq!(settle_deadline(ran, listing, None, Duration::from_millis(window)), expected, "{name}");
    }
    for (name, ran, listing, cut, expected) in [
        ("cut without work", &runs[..0], None, 90, None),
        ("cut after listing", &runs[..0], Some(at(20)), 90, Some(at(1090))),
        ("cut after runs", &runs[..], Some(at(60)), 90, Some(at(1090))),
        ("run after cut", &runs[..], None, 30, Some(at(1070))),
        ("listing after cut", &runs[..], Some(at(80)), 75, Some(at(1080))),
    ] {
        assert_eq!(settle_deadline(ran, listing, Some(at(cut)), Duration::from_secs(1)), expected, "{name}");
    }
}

#[test]
fn settlement_clears_provisional_ids_but_retains_each_settled_result() {
    let start = Instant::now();
    for (name, decision, settled, ids, pending) in [
        ("quiet", WatchDecision::default(), true, ["result-a", "result-b", "result-c"], vec![]),
        ("one group", WatchDecision { changed: [("r1".into(), "input.py".into())].into(), ..Default::default() },
            true, ["", "result-b", ""], vec!["a", "c"]),
        ("lost", WatchDecision { lost_runs: ["r1".into(), "r2".into()].into(), ..Default::default() },
            true, ["", "", ""], vec!["a", "b", "c"]),
        ("one lost group", WatchDecision { lost_runs: ["r1".into()].into(), ..Default::default() },
            true, ["", "result-b", ""], vec!["a", "c"]),
        ("told", WatchDecision { told: true, ..Default::default() }, true, ["", "", ""], vec![]),
        ("unusable", WatchDecision::default(), false, ["", "", ""], vec![]),
    ] {
        let mut report = Report {
            ran: vec![run(start, "a", "r1"), run(start, "b", "r2"), run(start, "c", "r1")],
            ..Report::default()
        };
        apply_watch_decision(&mut report, &decision, settled);
        assert!(report.ran.iter().all(|run| run.staged_run.is_none()), "{name}");
        assert_eq!(report.ran.iter().map(|run| run.result_id.as_str()).collect::<Vec<_>>(), ids, "{name}");
        assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), pending, "{name}");
    }
}

#[test]
fn lost_reports_add_a_finding_without_replacing_the_first_unkept_line() {
    let mut report = Report {
        ran: vec![run(Instant::now(), "py:affected", "r1")],
        unkept_line: Some("earlier".into()),
        ..Report::default()
    };
    apply_watch_decision(&mut report, &WatchDecision { lost_runs: ["r1".into()].into(), ..Default::default() }, true);
    assert_eq!(report.unkept_line.as_deref(), Some("earlier"));
    assert_eq!(report.findings.len(), 1);
    assert!(report.findings[0].contains("lost reports"));
    assert!(report.findings[0].contains("py:affected"));
}

pub(crate) struct LossJudge;

impl Watcher for LossJudge {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

impl WatchJudge for LossJudge {
    fn judge(&self, (_, start): (SystemTime, Instant), _: &[Row], _: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        if reports.iter().any(|r| matches!(r, WatchReport::Lost { received, .. } if *received > start)) {
            WatchJudgment::Lost
        } else {
            WatchJudgment::Kept
        }
    }
}

struct TimedLoss(WatchReport);

impl Watcher for TimedLoss {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { vec![self.0.clone()] }
}

impl WatchJudge for TimedLoss {
    fn judge(&self, start: (SystemTime, Instant), reads: &[Row], evidence: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        LossJudge.judge(start, reads, evidence, reports)
    }
}

macro_rules! lost_settlement_cases {
    ($(($name:ident, $run_start:expr, $listing_start:expr, $run_kept:expr, $listing_kept:expr, $finding:expr)),* $(,)?) => {
        $(#[test] fn $name() {
            lost_reports_withdraw_only_covered_stages_and_settle_the_rest(
                stringify!($name), $run_start, $listing_start, $run_kept, $listing_kept, $finding,
            );
        })*
    };
}

lost_settlement_cases!(
    (loss_both_covered, 5, 5, false, false, true),
    (loss_run_covered, 5, 15, false, true, true),
    (loss_listing_covered, 15, 5, true, false, true),
    (loss_equal_to_receipt, 10, 10, true, true, false),
    (loss_after_receipt, 15, 15, true, true, false),
);

fn lost_reports_withdraw_only_covered_stages_and_settle_the_rest(
    name: &str, run_start: u64, listing_start: u64, run_kept: bool, listing_kept: bool, has_finding: bool,
) {
        let origin = Instant::now();
        let at = |ms| origin + Duration::from_millis(ms);
        let store = store_memory::Memory::default();
        store.start_call(&CallStart {
            pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove,
        }).unwrap();
        let mut runs = Vec::new();
        let mut result_ids = Vec::new();
        for (test, started) in [("py:early", run_start), ("py:later", 15)] {
            let saved = SavedRun {
                test, key: test, rows: &[], duration_ms: None, platform: "test", outcome: "pass", reason: None,
                output: "", caller: "test", group: None,
            };
            let staged = store.save_runs_unsettled(UnsettledRun {
                runs: &[saved], ended_at: UNIX_EPOCH, ended_monotonic: at(started + 7), runner: "py", root: "a",
                tools: &[], files: &[], replaced: &[], kept: &[], build_reads: &[], build_writes: &[],
            }).unwrap();
            let mut ran = run(at(started), test, &staged.id);
            ran.result_id = staged.result_ids[0].clone();
            result_ids.push(ran.result_id.clone());
            runs.push(ran);
        }
        let listing_id = store.save_listing_unsettled(UnsettledListing {
            source: "py:listing", key: "listing-key", rows: &[], ended_at: UNIX_EPOCH,
            ended_monotonic: at(listing_start + 7),
            outcome: Some(UnsettledListingOutcome::Failed { failure: "listing failure" }),
            note: None, build_reads: &[], build_writes: &[],
        }).unwrap();
        let listings = [StagedListing {
            id: listing_id, source: "py:listing".into(), started: (UNIX_EPOCH, at(listing_start)), reads: vec![],
            evidence: Default::default(), unwatched_link: None,
        }];
        let missing = MissingStore::new(&store).with_settlement(&store);
        let watcher = TimedLoss(WatchReport::Lost { since: origin, received: at(10), folder: None });
        let mut report = Report { ran: runs, ..Report::default() };
        WatchWork::default().settle_window((&watcher, Duration::ZERO), &missing, &mut report, Some(at(22)), &listings).unwrap();

        assert!(store.observation_of(&result_ids[1]).unwrap().is_some(), "{name}: later run must settle");
        assert_eq!(store.observation_of(&result_ids[0]).unwrap().is_some(), run_kept, "{name}: first run");
        assert_eq!(!store.inventories_of("py:listing").unwrap().is_empty(), listing_kept, "{name}: listing");
        assert_eq!(report.ran[0].result_id == result_ids[0], run_kept, "{name}: first result");
        assert_eq!(report.ran[1].result_id, result_ids[1], "{name}: later result");
        assert_eq!(!report.findings.is_empty(), has_finding, "{name}: loss finding");
        if !has_finding {
            assert!(report.unkept_line.is_none(), "{name}: no lost line");
        }
}

struct Refusal;

impl Watcher for Refusal {
    fn mode(&self) -> WatchMode { WatchMode::Directories }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> {
        vec![
            WatchReport::Lost { since: deadline, received: deadline, folder: None },
            WatchReport::CannotWatch { received: deadline, folder: "/repo/new".into(), cause: "Permission denied (os error 13)".into() },
        ]
    }
}

impl WatchJudge for Refusal {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        panic!("a refused watch must end the call before judging any run")
    }
}

#[derive(Default)]
pub(super) struct Withdrawals(pub(super) Mutex<Vec<String>>, Mutex<bool>);

impl RunSettlement for Withdrawals {
    fn save_runs_unsettled(&self, _: UnsettledRun<'_>) -> Result<StagedRun, String> { unreachable!() }
    fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> { unreachable!() }
    fn settle_call(&self) -> Result<(), String> {
        self.0.lock().unwrap().push("settle".into());
        Ok(())
    }
    fn withdraw_run(&self, id: &str) -> Result<(), String> {
        self.0.lock().unwrap().push(format!("run:{id}"));
        if std::mem::take(&mut *self.1.lock().unwrap()) {
            return Err("withdrawal failed".into());
        }
        Ok(())
    }
    fn withdraw_listing(&self, id: &str) -> Result<(), String> {
        self.0.lock().unwrap().push(format!("listing:{id}"));
        Ok(())
    }
}

#[test]
fn refused_watch_withdraws_the_whole_call_without_releasing_receipts() {
    let start = Instant::now();
    let mut unstaged = run(start, "unstaged", "unused");
    unstaged.staged_run = None;
    let listings = [("l1", "py:a"), ("l2", "py:b")];
    for (name, ran, end, staged, expected) in [
        ("groups and listings", vec![run(start, "a", "r1"), run(start, "b", "r2"), run(start, "c", "r1")],
            Some(start), &listings[..], vec!["run:r1", "run:r2", "listing:l1", "listing:l2"]),
        ("only listings", vec![], Some(start), &listings[..], vec!["listing:l1", "listing:l2"]),
        ("unstaged run", vec![unstaged], None, &[][..], vec![]),
        ("unstaged listing", vec![], Some(start), &[][..], vec![]),
    ] {
        let store = store_memory::Memory::default();
        let withdrawals = Withdrawals::default();
        let missing = MissingStore::new(&store).with_settlement(&withdrawals);
        let mut report = Report { ran, receipt_to_write: true, ..Report::default() };
        let mut work = WatchWork::default();
        work.receipts.push(QueuedReceipt {
            receipt: Receipt {
                node: "repo".into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
                outside: Default::default(), tests: vec![], children: vec![], complete: true,
            },
            kept: vec![], previous: None, runs: 0..report.ran.len(), left_out: 0, left_files: 0,
        });
        let staged: Vec<_> = staged.iter().map(|&(id, source)| StagedListing {
            id: id.into(), source: source.into(), started: (UNIX_EPOCH, start), reads: vec![],
            evidence: Default::default(), unwatched_link: None,
        }).collect();
        let Err(RunFault::Failed(error)) = work.settle_window((&Refusal, Duration::ZERO), &missing, &mut report, end, &staged)
            else { panic!("{name}: expected cannot-watch") };
        assert_eq!(ToolFault::from_text(&error).unwrap().reason, "cannot-watch", "{name}");
        let cause = ToolFault::cause(&error).unwrap();
        assert!(cause.contains("/repo/new"), "{name}");
        assert!(cause.contains("Permission denied (os error 13)"), "{name}");
        assert_eq!(report.faults[0].reason, "cannot-watch", "{name}");
        assert_eq!(*withdrawals.0.lock().unwrap(), expected, "{name}");
        assert!(report.ran.iter().all(|r| r.staged_run.is_none()), "{name}");
        for r in &report.ran {
            assert_eq!(r.result_id, if r.case.id == "unstaged" { "result-unstaged" } else { "" }, "{name}");
        }
        assert!(work.receipts.is_empty() && report.receipts.is_empty(), "{name}");
        assert_eq!(report.receipt_written, Some(false), "{name}");
        assert!(!report.receipt_to_write, "{name}");
        assert!(report.unkept_line.is_none() && report.findings.is_empty() && !report.told, "{name}");
    }
}

#[test]
fn failed_withdrawal_stops_settlement_writes_and_latches_store() {
    let start = Instant::now();
    let store = store_memory::Memory::default();
    let withdrawals = Withdrawals::default();
    *withdrawals.1.lock().unwrap() = true;
    let missing = MissingStore::new(&store).with_settlement(&withdrawals);
    let mut report = Report {
        ran: vec![run(start, "a", "r1"), run(start, "b", "r2")],
        ..Report::default()
    };
    let mut work = WatchWork { told: true, ..Default::default() };
    work.receipts.push(QueuedReceipt {
        receipt: Receipt {
            node: "repo".into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
            outside: Default::default(), tests: vec![], children: vec![], complete: true,
        },
        kept: vec![], previous: None, runs: 0..report.ran.len(), left_out: 0, left_files: 0,
    });
    let listings = [
        StagedListing {
            id: "l1".into(), source: "py:a".into(), started: (UNIX_EPOCH, start), reads: vec![],
            evidence: Default::default(), unwatched_link: None,
        },
        StagedListing {
            id: "l2".into(), source: "py:b".into(), started: (UNIX_EPOCH, start), reads: vec![],
            evidence: Default::default(), unwatched_link: None,
        },
    ];
    let (_, _, saved) = work.settle_window(
        (&LossJudge, Duration::ZERO), &missing, &mut report, Some(start), &listings,
    ).unwrap();
    assert!(!saved);
    assert!(missing.unusable());
    assert!(missing.save_failed());
    assert_eq!(missing.settle_staged(|settlement| settlement.settle_call()), Ok(false));
    assert!(work.receipts.is_empty());
    assert!(report.receipts.is_empty());
    assert_ne!(report.receipt_written, Some(true));
    assert_eq!(*withdrawals.0.lock().unwrap(), ["run:r1"]);
}

#[test]
fn no_runs_or_listings_skip_the_watch_window() {
    let work = WatchWork { cut: Some(Instant::now()), ..Default::default() };
    let decision = decide(&work, (&LossJudge, Duration::MAX), &Report::default(), None, &[]).unwrap();
    assert_eq!(decision, WatchDecision::default());
}

#[test]
fn deadline_overflow_withdraws_every_stage_without_settling() {
    let start = Instant::now();
    let store = store_memory::Memory::default();
    let withdrawals = Withdrawals::default();
    let missing = MissingStore::new(&store).with_settlement(&withdrawals);
    let mut report = Report { ran: vec![run(start, "a", "r1"), run(start, "b", "r1")], ..Default::default() };
    let listings = [StagedListing {
        id: "l1".into(), source: "py:a".into(), started: (UNIX_EPOCH, start), reads: vec![],
        evidence: Default::default(), unwatched_link: None,
    }];
    WatchWork::default().settle_window(
        (&LossJudge, Duration::MAX), &missing, &mut report, Some(start), &listings,
    ).unwrap();
    assert!(report.faults.is_empty());
    let line = "the system lost reports of changes during the run; tests left: a, b (2).";
    assert_eq!(report.unkept_line.as_deref(), Some(line));
    assert_eq!(report.findings, [line]);
    report.exit = cjin_report::finish::exit_code(&report);
    assert_eq!(report.exit, 5);
    let text = report.text();
    assert!(text.contains(&format!("{line} Repeat the same command.")), "{text}");
    assert_eq!(*withdrawals.0.lock().unwrap(), ["run:r1", "listing:l1"]);
    assert!(report.ran.iter().all(|r| r.staged_run.is_none() && r.result_id.is_empty()));
    assert_eq!(report.remaining, 2);
}

struct SettlementRows;

impl cjin_rows::RowSource for SettlementRows {
    fn top(&self) -> &std::path::Path { std::path::Path::new("/repo") }
    fn private(&self, _: &std::path::Path) -> bool { false }
    fn declared_outside(&self, _: &std::path::Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(
        &self, _: &std::collections::BTreeSet<PathBuf>, _: &std::collections::BTreeMap<PathBuf, &'static str>,
        _: &std::collections::BTreeSet<PathBuf>, _: &std::collections::BTreeSet<String>,
        _: &std::collections::BTreeSet<PathBuf>,
    ) -> cjin_rows::ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { unreachable!() }
}

struct SettlementRunners;

impl crate::Runners for SettlementRunners {
    fn runner(&self, _: &str) -> &dyn cjin_runner::Runner { unreachable!() }
}

#[test]
fn settle_consumes_bound_placement_on_retryable_read_before_recovery() {
    check_settle_bound_placement(true);
}

#[test]
fn settle_keeps_a_pending_build_failure_at_bound() {
    check_settle_bound_placement(false);
}

fn check_settle_bound_placement(retryable: bool) {
    use cjin_store::{Deadline, Receipts};
    use std::sync::atomic::AtomicBool;

    {
        let store = if retryable {
            store_memory::Memory::default().with_deadline(Deadline::new(Duration::ZERO))
        } else {
            store_memory::Memory::default()
        };
        if !retryable {
            store.save_failed_inventory("py:a", "key", &[], "a does not compile").unwrap();
        }
        let missing = MissingStore::new(&store).with_settlement(&store);
        let repo = repo_fake::Fake(Default::default(), Default::default(), Default::default());
        let ting = ting_fake::Fake::default();
        let config = cjin_cases::JinConfig::default();
        let checks = AtomicBool::new(true);
        let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let world = crate::World {
            top: std::path::Path::new("/repo"), config: &config, store: &store, ting: &ting, repo: &repo,
            runners: &SettlementRunners, rows: &SettlementRows, platform: "test", permit: &permit,
            checks_passed: &checks, say: &|_| {},
        };
        let mut work = WatchWork {
            placement: Some(RunFault::Stopped(cjin_runner::StopKind::Bound, "ting:cut".into())),
            placement_build: (!retryable).then(|| "1:a does not compile".into()),
            ..Default::default()
        };
        if retryable {
            work.receipts.push(QueuedReceipt {
                receipt: Receipt {
                    node: "zone:a".into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
                    outside: Default::default(), tests: vec![], children: vec![], complete: true,
                },
                kept: vec![], previous: None, runs: 0..0, left_out: 0, left_files: 0,
            });
        }
        let mut proved = crate::Proved::default();
        let mut report = Report { refusal: Some("py:a".into()), ..Default::default() };
        if !retryable {
            report.real_stop(cjin_report::StopKind::Failed, "a does not compile".into());
            report.exit = 1;
        }
        if retryable {
            missing.findings().unwrap();
            assert!(missing.unusable() && missing.read_budget_passed());
        }
        work.settle(Some((&LossJudge, Duration::ZERO)), &world, &missing, &mut proved, &mut report, false).unwrap();
        assert!(work.placement.is_none());
        assert!(work.placement_build.is_none());
        assert!(report.shown_findings().any(|line| line.contains("cut")));
        if retryable {
            assert!(!work.closed);
            assert!(work.receipts.is_empty());
            assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"));
            assert!(missing.read_window(Deadline::DEFAULT));
            assert!(store.latest_receipt("zone:a", "zut").unwrap().is_none());
            let mut recovered = Report { refusal: Some("py:b".into()), ..Default::default() };
            work.settle(Some((&LossJudge, Duration::ZERO)), &world, &missing, &mut proved, &mut recovered, false).unwrap();
            assert!(work.closed);
            assert!(recovered.faults.is_empty());
            assert!(!recovered.shown_findings().any(|line| line.contains("cut")));
            assert!(store.latest_receipt("zone:a", "zut").unwrap().is_none());
        } else {
            assert_eq!(proved.listings_saved, 0);
            assert_eq!(store.inventories_of("py:a").unwrap()[0].failure.as_deref(), Some("a does not compile"));
            assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"));
            assert_eq!(report.exit, 1);
        }
    }
}
