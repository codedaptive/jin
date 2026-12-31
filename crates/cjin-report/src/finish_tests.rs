use crate::{LateFault, Ran, Report};
use cjin_cases::{TestCase, TestKind, ToolFault};
use std::time::Instant;

macro_rules! exit_code_rows {
    ($($name:ident: ($told:expr, $case:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report { told: $told, ..Report::default() };
            match $case {
                "late" => report.add_late_fault(LateFault {
                    fault: ToolFault::new("wait-error", "retry"), met: Instant::now(),
                }),
                "early" => report.add_fault(ToolFault::new("wait-error", "retry")),
                "failed" => report.ran.push(Ran {
                    case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
                    outcome: "fail".into(), why_error: String::new(), reason: None, seconds: Some(0.0), result_id: String::new(),
                    output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                    why: vec![], duration_ms: Some(0), file_duration_ms: None,
                }),
                "unknown left" => report.bound_left_unknown = true,
                _ => {}
            }
            assert_eq!(crate::finish::exit_code(&report), $expected);
        })+
    };
}

exit_code_rows! {
    not_told_no_fault: (false, "none", 0),
    told_no_fault: (true, "none", 5),
    not_told_late_fault: (false, "late", 4),
    told_late_fault: (true, "late", 5),
    not_told_early_fault: (false, "early", 4),
    told_early_fault: (true, "early", 4),
    not_told_failed_run: (false, "failed", 1),
    told_failed_run: (true, "failed", 1),
    not_told_bound_left_unknown: (false, "unknown left", 5),
}

#[test]
fn a_refusal_that_is_only_a_held_line_exits_4() {
    let report = Report { refusal_endings: vec![(None, "the bound passed. cut".into())], ..Report::default() };
    assert_eq!(crate::finish::exit_code(&report), 4);
}
