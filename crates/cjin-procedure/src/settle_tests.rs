// codechi:test zut
use super::settle_deadline;
use crate::apply_watch_decision::apply_watch_decision;
use crate::watch_decision::WatchDecision;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};
use std::time::{Duration, Instant, UNIX_EPOCH};

fn run(start: Instant, test: &str, stage: &str) -> Ran {
    Ran {
        case: TestCase { id: test.into(), runner: "py".into(), kind: TestKind::Pytest { node: test.into() } },
        outcome: "pass".into(), why_error: String::new(), reason: None, seconds: None,
        result_id: format!("result-{test}"), output: String::new(), rows: Vec::new(), reads: Vec::new(),
        compiled: Default::default(), why: Vec::new(), duration_ms: None, file_duration_ms: None,
        started: UNIX_EPOCH + Duration::from_millis(30), started_monotonic: start,
        ended_at: UNIX_EPOCH + Duration::from_millis(37), evidence: Default::default(),
        tests_left: Vec::new(), staged_run: Some(stage.into()),
    }
}

#[test]
fn settle_deadline_uses_the_last_end_even_when_runs_return_out_of_order() {
    let origin = Instant::now();
    let at = |ms| origin + Duration::from_millis(ms);
    let runs = [run(at(40), "a", "r1"), run(at(10), "b", "r2")];
    for (name, ran, listing, window, expected) in [
        ("nothing", &runs[..0], None, 1000, None),
        ("listing only", &runs[..0], Some(at(20)), 1000, Some(at(1020))),
        ("run last", &runs[..], Some(at(44)), 1000, Some(at(1047))),
        ("listing last", &runs[..], Some(at(50)), 1000, Some(at(1050))),
        ("no delay", &runs[..], None, 0, Some(at(47))),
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
