// codechi:test zut
use crate::{Ran, Report};
use cjin_cases::{TestCase, TestKind};

pub(crate) fn row(outcome: &str) -> Ran {
    Ran {
        case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
        outcome: outcome.into(), seconds: Some(0.125), why_error: String::new(), reason: None, result_id: String::new(),
        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![],
        duration_ms: Some(125), file_duration_ms: None,
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), tests_left: vec![], staged_run: None,
    }
}

#[test]
fn reason_and_padding() {
    let mut failures = Vec::new();
    for (seconds, duration_ms, file_duration_ms, why_error, reason, expected) in [
        (Some(0.125), Some(125), None, "", None, "ran fail  0.12s py:t"),
        (Some(0.125), Some(125), None, "missing input", None, "ran fail  0.12s py:t"),
        (Some(0.125), Some(125), None, "", Some(cjin_rows::Reason::Exit(3)), "ran fail  0.12s py:t (exit 3)"),
        (None, None, Some(12_000), "", None, "ran fail  unmeasured py:t"),
    ] {
        let mut ran = row("fail");
        ran.seconds = seconds;
        ran.duration_ms = duration_ms;
        ran.file_duration_ms = file_duration_ms;
        ran.why_error = why_error.into();
        ran.reason = reason;
        let report = Report { ran: vec![ran], ..Report::default() };
        let text = report.text();
        let actual = text.lines().next();
        if actual != Some(expected) {
            failures.push(format!("expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
