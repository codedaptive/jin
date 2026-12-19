use super::{work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    for (refusal, failed, remaining, expected) in [
        (Some("refused"), true, 2, 4),
        (None, true, 2, 1),
        (None, false, 2, 5),
        (None, false, 0, 5),
    ] {
        let mut report = Report { refusal: refusal.map(str::to_owned), remaining, ..Report::default() };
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
        if expected == 5 && remaining > 0 {
            assert_eq!(report.findings, ["git failed", &format!("{remaining} tests are left to run; repeat: cjin prove --level zut")]);
        } else {
            assert_eq!(report.findings, ["git failed"]);
        }
    }
}
