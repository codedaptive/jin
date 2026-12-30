// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{Row, WT};

#[test]
fn early_with_rows_keeps_reads_only_for_reported_cases() {
    let cases = ["test_a.py::test_one", "test_a.py::test_two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let failed = Reports::from([("test_a.py::test_one".into(), ("fail".into(), "failed".into(), 5, Default::default()))]);
    for (early, expected) in [
        (failed, Some(vec![Some(("fail".to_string(), vec![Row::new(WT, "bin/codeteam-land", "-")])), None])),
        (Reports::new(), None),
    ] {
        let rows = vec![Row::new(WT, "bin/codeteam-land", "-")];
        let launched = TestRun {
            build_records: Default::default(),
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
            leftovers: vec![], input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
            output: String::new(), duration_ms: None, file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
        };
        let actual = early_with_rows(&cases.each_ref(), &early, &launched, rows).map(|error| {
            let RunError { ending: Ending::Partial, kept, .. } = error else { panic!("{error:?}") };
            kept.into_iter().map(|run| run.map(|test| (test.outcome, test.rows))).collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{early:?}");
    }
}
