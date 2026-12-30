// codechi:test zut
use super::*;
use cjin_cases::TestKind;

#[test]
fn error_finding_names_the_runners_file_of_an_errored_case() {
    let case = TestCase {
        id: "c:pkg/test/dir::a::one".into(), runner: "c".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "test".into(), target: "dir".into(), name: "a::one".into() },
    };
    let launch = Launch { files: [(case.id.clone(), "pkg/tests/dir/".to_string())].into_iter().collect(), ..Launch::default() };
    for (outcome, expected) in [
        ("error", Some(("c:pkg/test/dir::a::one", vec!["pkg/tests/dir/".to_string()], "c:pkg/test/dir::a::one: did not build"))),
        ("fail", None),
    ] {
        let run = TestRun {
            started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
            ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: outcome.into(), why: "did not build".into(), output: String::new(),
            leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: Vec::new(), fault: None,
        };
        let found = error_finding(&launch, &case, &run).map(|finding| match finding {
            Finding::Event { kind: "error", test, files, message } => (test, files, message),
            Finding::Event { kind, .. } | Finding::Feedback { kind, .. } => panic!("{outcome}: finding of kind {kind}"),
        });
        assert_eq!(found.as_ref().map(|(test, files, message)| (*test, files.clone(), message.as_str())), expected, "{outcome}");
    }
}
