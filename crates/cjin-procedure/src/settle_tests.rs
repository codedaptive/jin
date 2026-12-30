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
use cjin_store::{Receipt, RunSettlement, StagedRun, UnsettledListing, UnsettledRun};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn run(start: Instant, test: &str, stage: &str) -> Ran {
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
        ("lost", WatchDecision { lost: true, ..Default::default() }, true, ["", "", ""], vec!["a", "b", "c"]),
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
    apply_watch_decision(&mut report, &WatchDecision { lost: true, ..Default::default() }, true);
    assert_eq!(report.unkept_line.as_deref(), Some("earlier"));
    assert_eq!(report.findings.len(), 1);
    assert!(report.findings[0].contains("lost reports"));
    assert!(report.findings[0].contains("py:affected"));
}

struct LossJudge;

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

#[test]
fn only_loss_judged_against_a_staged_run_withdraws_it() {
    let since = Instant::now();
    let mut unstaged = run(since, "a", "r0");
    unstaged.staged_run = None;
    let runs = [unstaged, run(since + Duration::from_millis(2), "b", "r1")];
    for (ms, withdraw) in [(1, false), (2, false), (3, true)] {
        let reports = [WatchReport::Lost { since, received: since + Duration::from_millis(ms) }];
        let decision = WatchDecision::judge(&LossJudge, &runs, &reports);
        assert_eq!(decision.withdraw("r1"), withdraw, "loss at {ms} ms");
    }
}

struct Refusal;

impl Watcher for Refusal {
    fn mode(&self) -> WatchMode { WatchMode::Directories }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> {
        vec![
            WatchReport::Lost { since: deadline, received: deadline },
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
struct Withdrawals(Mutex<Vec<String>>);

impl RunSettlement for Withdrawals {
    fn save_runs_unsettled(&self, _: UnsettledRun<'_>) -> Result<StagedRun, String> { unreachable!() }
    fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> { unreachable!() }
    fn settle_call(&self) -> Result<(), String> { panic!("a refused watch must not settle") }
    fn withdraw_run(&self, id: &str) -> Result<(), String> {
        self.0.lock().unwrap().push(format!("run:{id}"));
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
fn deferred_placement_is_consumed_once_and_counts_only_saved_work_unless_told() {
    for (told, saved, no_progress) in [(false, 0, true), (false, 1, false), (true, 0, false)] {
        let mut work = WatchWork {
            placement: Some(RunFault::Stopped(cjin_runner::StopKind::Bound, "ting:cut".into())),
            told, ..Default::default()
        };
        let proved = crate::Proved { listings_saved: saved, ..Default::default() };
        let mut report = Report { refusal: Some("py:a".into()), ..Default::default() };
        work.finish_placement(&proved, &mut report).unwrap();
        assert!(work.placement.is_none());
        assert_eq!(report.faults.iter().any(|fault| fault.reason == "no-progress"), no_progress);
        assert_eq!(report.shown_findings().any(|line| line.contains("cut")), !told);
        let mut retry = Report { refusal: Some("py:b".into()), ..Default::default() };
        work.finish_placement(&crate::Proved::default(), &mut retry).unwrap();
        assert!(retry.faults.is_empty() && retry.shown_findings().next().is_none());
    }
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
    let listings = [StagedListing { id: "l1".into(), source: "py:a".into(), started: (UNIX_EPOCH, start), reads: vec![] }];
    let (decision, _, _) = WatchWork::default().settle_window(
        (&LossJudge, Duration::MAX), &missing, &mut report, Some(start), &listings,
    ).unwrap();
    assert!(decision.overflow && !decision.lost);
    assert!(report.faults.is_empty());
    let line = report.unkept_line.as_deref().unwrap();
    assert!(line.contains("deadline is out of range"));
    assert!(!line.contains("lost reports"));
    assert_eq!(cjin_report::finish::exit_code(&report), 5);
    assert_eq!(*withdrawals.0.lock().unwrap(), ["run:r1", "listing:l1"]);
    assert!(report.ran.iter().all(|r| r.staged_run.is_none() && r.result_id.is_empty()));
    assert_eq!(report.remaining, 2);
}
