// codechi:test zut
use crate::{finish::exit_code, Answer, Report};
use cjin_cases::{TestCase, TestKind, ToolFault};

#[test]
fn exit_code_by_condition() {
    for (name, plan, unknown, stopped, remaining, fault, failed, build_failed, expected) in [
        ("plain unknown", false, true, false, 0, false, false, false, 5),
        ("plan unknown", true, true, false, 0, false, false, false, 0),
        ("plan stopped unknown", true, true, true, 0, false, false, false, 5),
        ("plain stopped", false, false, true, 0, false, false, false, 5),
        ("plan remaining", true, false, false, 1, false, false, false, 5),
        ("plan unknown fault", true, true, false, 0, true, false, false, 4),
        ("plan unknown failed answer", true, true, false, 0, false, true, false, 1),
        ("build fails over fault and unknown", false, true, false, 0, true, false, true, 1),
        ("build fails with stop", false, false, true, 0, false, false, true, 1),
    ] {
        let mut report = Report { plan, total_unknown: unknown, stopped, remaining, build_failed, ..Default::default() };
        if fault {
            report.add_fault(ToolFault::new("git", "run git"));
        }
        if failed {
            report.answered.push((
                TestCase { id: "p:x".into(), runner: "p".into(), kind: TestKind::Pytest { node: "x".into() } },
                Answer { outcome: "fail".into(), result_id: "r".into(), message: String::new() },
            ));
        }
        assert_eq!(exit_code(&report), expected, "{name}");
    }
}
