use crate::{LateFault, Ran, Report};
use cjin_cases::{TestCase, TestKind, ToolFault};
use std::time::Instant;

macro_rules! told_ending_rows {
    ($($name:ident: ($told:expr, $case:expr, $exit:expr, $stop:expr, $finding:expr, $last:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report { told: $told, ..Report::default() };
            match $case {
                "late" => report.add_late_fault(LateFault {
                    fault: ToolFault::new("wait-error", "retry"), met: Instant::now(),
                }),
                "early" => report.add_fault(ToolFault::new("wait-error", "retry")),
                "bound" => {
                    report.total_unknown = true;
                    report.stop_line = Some("the bound passed; work remains. Repeat the same command.".into());
                }
                "already told" => {
                    report.stop_line = Some("Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.".into());
                }
                "failed" => {
                    report.ran.push(Ran {
                        case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
                        outcome: "fail".into(), why_error: String::new(), reason: None, seconds: 0.0, result_id: String::new(),
                        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                        why: vec![], duration_ms: 0,
                    });
                    report.stop_line = Some("ran fail py:t".into());
                }
                _ => {}
            }
            report.told_ending(0);
            assert_eq!(report.exit, $exit);
            assert_eq!(report.stop_line.as_deref(), $stop);
            assert_eq!(report.findings, $finding);
            let text = report.text();
            assert_eq!(text.lines().last(), Some($last), "{text}");
            if $case == "late" {
                assert_eq!(text.matches("tool fault: wait-error; slower path: retry").count(), 1, "{text}");
                assert!(text.find("tool fault: wait-error; slower path: retry").unwrap() < text.rfind($last).unwrap(), "{text}");
            }
            if $case == "bound" {
                assert!(text.find("Jin was told to stop; it ended 0 runs and launched nothing more.").unwrap() < text.rfind($last).unwrap(), "{text}");
            }
        })+
    };
}

told_ending_rows! {
    told_nothing_left: (true, "none", 5,
        Some("Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
        Vec::<&str>::new(), "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
    told_late_fault: (true, "late", 5,
        Some("Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
        Vec::<&str>::new(), "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
    bound_first_then_told: (true, "bound", 5,
        Some("the bound passed; work remains. Repeat the same command."),
        vec!["Jin was told to stop; it ended 0 runs and launched nothing more."],
        "the bound passed; work remains. Repeat the same command."),
    told_stop_already_named: (true, "already told", 5,
        Some("Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
        Vec::<&str>::new(), "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command."),
    told_early_fault: (true, "early", 4, None,
        vec!["Jin was told to stop; it ended 0 runs and launched nothing more."],
        "tool fault: wait-error; slower path: retry"),
    told_failed_run: (true, "failed", 1, Some("ran fail py:t"),
        vec!["Jin was told to stop; it ended 0 runs and launched nothing more."], "ran fail py:t"),
    not_told_nothing_left: (false, "none", 0, None, Vec::<&str>::new(),
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 0"),
}
