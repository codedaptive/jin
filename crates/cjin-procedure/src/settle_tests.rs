// codechi:test zut
use super::{decide, settle_deadline};
use crate::apply_watch_decision::apply_watch_decision;
use crate::watch_decision::WatchDecision;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher};
use std::path::PathBuf;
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
        assert_eq!(settle_deadline(ran, listing, Duration::from_millis(window)), expected, "{name}");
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

#[test]
fn an_overflowing_window_fails_before_draining_or_publishing() {
    let mut report = Report { ran: vec![run(Instant::now(), "a", "r1")], ..Report::default() };
    assert!(matches!(decide(&LossJudge, Duration::MAX, &mut report, None, false), Err(cjin_runner::RunFault::Failed(_))));
    assert_eq!(report.faults[0].reason, "cannot-watch");
    assert!(report.ran[0].result_id.is_empty());
    assert!(report.ran[0].staged_run.is_none());
    assert_eq!(report.receipt_written, Some(false));
}
