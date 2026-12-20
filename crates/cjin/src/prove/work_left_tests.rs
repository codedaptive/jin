use super::{work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{Ran, Report};

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let git = ToolFault::new("git", "the same command once git answers");
    for (refusal, failed, remaining, faults, expected, expected_faults, expected_findings) in [
        (Some("refused"), true, 2, vec![], 1, vec![], vec!["git failed"]),
        (Some("refused"), false, 2, vec![], 4, vec![ToolFault::internal()], vec!["git failed"]),
        (None, false, 2, vec![git.clone()], 4, vec![git], vec!["git failed"]),
        (None, true, 2, vec![], 1, vec![], vec!["git failed"]),
        (None, false, 2, vec![], 5, vec![], vec!["git failed", "2 tests are left to run; repeat: cjin prove --level zut"]),
        (None, false, 0, vec![], 5, vec![], vec!["git failed", "how many tests are left to run is not yet known; repeat: cjin prove --level zut"]),
    ] {
        let mut report = Report { refusal: refusal.map(str::to_owned), remaining, faults, ..Report::default() };
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        work_left(&mut report, "git failed".into(), &args);
        assert_eq!(report.exit, expected, "{refusal:?} failed={failed} remaining={remaining}");
        assert_eq!(report.faults, expected_faults, "{refusal:?} failed={failed} remaining={remaining}");
        assert_eq!(report.findings, expected_findings, "{refusal:?} failed={failed} remaining={remaining}");
    }
}
