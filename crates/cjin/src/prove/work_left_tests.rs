use super::{work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{Ran, Report};

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let git = ToolFault::new("git", "the same command once git answers");
    for (refusal, failed, remaining, faults, expected, expected_faults) in [
        (Some("refused"), true, 2, vec![], 1, vec![]),
        (Some("refused"), false, 2, vec![], 4, vec![ToolFault::internal()]),
        (None, false, 2, vec![git.clone()], 4, vec![git]),
        (None, true, 2, vec![], 1, vec![]),
        (None, false, 2, vec![], 5, vec![]),
        (None, false, 0, vec![], 5, vec![]),
    ] {
        let mut report = Report { refusal: refusal.map(str::to_owned), remaining, faults, ..Report::default() };
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), reason: None, seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        work_left(&mut report, "git failed".into(), &args);
        assert_eq!(report.exit, expected, "{refusal:?} failed={failed} remaining={remaining}");
        assert_eq!(report.faults, expected_faults, "{refusal:?} failed={failed} remaining={remaining}");
        if expected == 5 && remaining > 0 {
            assert_eq!(report.findings, ["git failed", &format!("{remaining} tests are left to run; repeat: cjin prove --level zut")]);
        } else {
            assert_eq!(report.findings, ["git failed"]);
        }
    }
}
