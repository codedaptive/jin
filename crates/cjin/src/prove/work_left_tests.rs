use super::{work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    for (refusal, failed, remaining, exit, expected) in [
        (Some("refused"), true, 2, 0, 1),
        (Some("refused"), false, 2, 0, 4),
        (None, false, 2, 4, 4),
        (None, true, 2, 0, 1),
        (None, false, 2, 0, 5),
        (None, false, 0, 0, 5),
    ] {
        let mut report = Report { exit, refusal: refusal.map(str::to_owned), remaining, ..Report::default() };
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
        work_left(&mut report, "listing stopped at bound".into(), &args);
        assert_eq!(report.exit, expected, "{refusal:?} failed={failed} remaining={remaining}");
        match (expected, remaining) {
            (5, 0) => assert_eq!(report.findings, ["listing stopped at bound", "repeat: cjin prove --level zut"]),
            (5, 2) => assert_eq!(report.findings, ["listing stopped at bound", "2 tests are left to run; repeat: cjin prove --level zut"]),
            _ => assert_eq!(report.findings, ["listing stopped at bound"]),
        }
    }
}
