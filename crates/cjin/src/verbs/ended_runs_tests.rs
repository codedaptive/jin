// codechi:test zut
use super::ended_runs;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Ran;

fn ran(output: &str) -> Ran {
    Ran {
        case: TestCase {
            id: "py:test_a.py::test_a".into(), runner: "py".into(),
            kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
        },
        outcome: "pending".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
        output: output.into(), rows: vec![], reads: vec![], compiled: Default::default(),
        why: vec![], duration_ms: 0,
    }
}

#[test]
fn counts_the_runs_a_told_stop_ended_and_the_call_it_ended() {
    let stopped = cjin_runner::told_to_stop("pytest");
    let finding = format!("1:{stopped}");
    let ended = [ran(&stopped), ran(&stopped), ran("1 passed")];
    for (row, runs, error, expected) in [
        ("nothing ran, the call ended", &ended[..0], stopped.as_str(), 1),
        ("two runs ended, one finished, the call ended", &ended[..], stopped.as_str(), 3),
        ("a 1: error is a finding, not a told stop", &ended[..0], finding.as_str(), 0),
    ] {
        assert_eq!(ended_runs(runs, error), expected, "{row}");
    }
}
