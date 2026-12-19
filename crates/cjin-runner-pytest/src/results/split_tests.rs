use super::{split, Reports};
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{RunError, TestRun};

#[test]
fn split_keeps_a_single_pass_without_reports_only_for_unread_scans() {
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() },
    };
    for (unread, expected) in [
        (true, Ok(vec!["pass".to_owned()])),
        (false, Err(RunError::Pending {
            message: "unknown test p:test".into(), fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None,
        })),
    ] {
        let run = TestRun {
            outcome: "pass".into(), output: String::new(), why: String::new(), duration_ms: 1,
            input_gap: 0, leftovers: vec![], rows: vec![], group: None,
        };
        let result = split(&[&case], Reports::new(), Some(0), run, None, unread);
        assert_eq!(result.map(|runs| runs.into_iter().map(|r| r.outcome).collect::<Vec<_>>()), expected, "unread={unread}");
    }
}
