use crate::{finish::exit_code, Answer, Fault, Report};
use cjin_cases::{TestCase, TestKind};

#[test]
fn a_stop_outranks_a_fault_and_a_fault_outranks_work_left() {
    for (outcome, remaining, exit) in [("pass", 0, 4), ("pass", 1, 4), ("fail", 1, 1)] {
        let case = TestCase { id: "p:x".into(), runner: "p".into(), kind: TestKind::Pytest { node: "x".into() } };
        let report = Report {
            answered: vec![(case, Answer { outcome: outcome.into(), result_id: "1".into(), message: String::new() })],
            fault: Some(Fault { reason: "no-runner".into(), slower_path: "add a runner".into() }),
            remaining,
            ..Report::default()
        };
        assert_eq!(exit_code(&report, false), exit, "{outcome} remaining={remaining}");
    }
}
