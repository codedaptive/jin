use super::*;

#[test]
fn early_error_row_gives_the_error_line() {
    let case = TestCase {
        id: "pytest:one".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "one".into() },
    };
    let output = "    @pytest.fixture\n    def broken():\n>       raise RuntimeError(\"boom\")\nE       RuntimeError: boom\n\ntest_a.py:5: RuntimeError";
    let reports = Reports::from([("one".into(), ("error".into(), output.into(), 1, Default::default()))]);
    let epoch = std::time::SystemTime::UNIX_EPOCH;
    let started_monotonic = std::time::Instant::now();
    let launched = TestRun {
        build_records: Default::default(),
        started: epoch + std::time::Duration::from_secs(1), started_monotonic,
        ended_at: epoch + std::time::Duration::from_secs(2), ended_monotonic: started_monotonic + std::time::Duration::from_secs(1),
        evidence: cjin_rows::RunEvidence { created: std::collections::BTreeSet::from(["made".into()]), ..Default::default() },
        leftovers: vec![], input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
        output: String::new(), duration_ms: None, file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
    };
    let Some(RunError { ending: Ending::Partial, kept, .. }) = early(&[&case], &reports, &launched) else { panic!() };
    let row = kept[0].as_ref().unwrap();
    assert_eq!(row.why, "RuntimeError: boom");
    assert_eq!(row.output, output);
    assert_eq!((row.started, row.started_monotonic, row.ended_at), (launched.started, launched.started_monotonic, launched.ended_at));
    assert_eq!(row.ended_monotonic, launched.ended_monotonic);
    assert_eq!(row.evidence, launched.evidence);
}
