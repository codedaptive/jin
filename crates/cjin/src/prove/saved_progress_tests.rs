// codechi:test zut
use super::saved_progress::saved_progress;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

fn ran((outcome, result_id): (&str, &str)) -> Ran {
    Ran {
        case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
        outcome: outcome.into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: result_id.into(),
        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
        evidence: Default::default(), tests_left: vec![], staged_run: None,
    }
}

#[test]
fn only_a_saved_listing_or_a_stored_result_is_progress() {
    for (row, results, listings_saved, expected) in [
        ("nothing", vec![], 0, false),
        ("a never-stored result alone", vec![("pass", "")], 0, false),
        ("a stored pass alone", vec![("pass", "r")], 0, true),
        ("a stored failure alone", vec![("fail", "r")], 0, true),
        ("a skipped result with an id", vec![("skipped", "r")], 0, false),
        ("never stored, then stored", vec![("pass", ""), ("pass", "r")], 0, true),
        ("a listing alone", vec![], 1, true),
        ("a listing with a never-stored result", vec![("pass", "")], 1, true),
    ] {
        let report = Report { ran: results.into_iter().map(ran).collect(), ..Report::default() };
        assert_eq!(saved_progress(&report, listings_saved), expected, "{row}");
    }
}
