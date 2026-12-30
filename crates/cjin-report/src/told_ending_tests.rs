use crate::{ran_line_tests::row, LateFault, Ran, Report};
use cjin_cases::ToolFault;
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
                    report.ran.push(Ran { seconds: Some(0.0), duration_ms: Some(0), ..row("fail") });
                    report.stop_line = Some("ran fail py:t".into());
                }
                _ => {}
            }
            report.told_ending(0);
            assert_eq!(report.exit, $exit);
            assert_eq!(report.stop_line.as_deref(), $stop);
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), $finding);
            assert!(report.findings.is_empty());
            if $exit == 5 && $case != "bound" {
                assert!(report.stop_kind.contains(&crate::StopKind::Told));
            }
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

#[test]
fn told_exit_five_completes_kept_then_lost_before_repeat() {
    let mut report = Report { told: true, ..Report::default() };
    report.told_ending(1);
    assert_eq!(report.exit, 5);
    report.complete_ending(Some(true));
    let saved = report.stop_line.clone();
    report.complete_ending(Some(false));
    assert_eq!(saved.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command."));
    assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept. Repeat the same command."));
}

#[test]
fn told_ending_keeps_the_watch_line_once_even_after_a_late_stop() {
    const WATCH: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    const BARE: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    const REPEATED: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept. Repeat the same command.";
    for (stop, held, expected) in [
        (None, WATCH, Some(REPEATED)),
        (Some(BARE), WATCH, Some(REPEATED)),
        (Some(WATCH), BARE, Some(WATCH)),
        (Some("the bound passed"), WATCH, Some("the bound passed")),
        (Some("ran fail py:t"), WATCH, Some("ran fail py:t")),
    ] {
        let mut report = Report { told: true, stop_line: stop.map(String::from), ..Report::default() };
        if stop == Some("ran fail py:t") {
            report.ran.push(row("fail"));
        }
        report.hold_ending(held.into());
        report.told_ending(0);
        assert_eq!(report.stop_line.as_deref(), expected, "{stop:?}");
        assert_eq!(report.text().matches("Jin was told to stop;").count(), 1, "{stop:?}");
        assert!(report.text().contains(WATCH), "{stop:?}");
    }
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
