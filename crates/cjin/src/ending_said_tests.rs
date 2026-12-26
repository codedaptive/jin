// codechi:test zut
use crate::ending_said::ending_said;
use cjin_report::{Report, StopKind};
use std::sync::atomic::AtomicBool;

const TOLD_BARE: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";
const TOLD_REPEAT: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

#[test]
fn proven_told_to_stop_prints_the_told_line_once() {
    for (name, report, expected_exit, told, told_last) in [
        (
            "core told ending",
            Report { exit: 5, stop_line: Some(TOLD_REPEAT.into()), stop_kind: Some(StopKind::Told), ..Report::default() },
            5, TOLD_REPEAT, true,
        ),
        (
            "late fault",
            Report { exit: 1, findings: vec![TOLD_BARE.into()], ..Report::default() },
            1, TOLD_BARE, false,
        ),
        ("no ending in the report", Report::default(), 5, TOLD_REPEAT, true),
    ] {
        let said = AtomicBool::new(false);
        let exit = crate::stop_exit::stop_exit(report.exit, true);
        ending_said(&report, &said);
        let out = format!("{}\n{}", report.text(), crate::stopped_line::stopped_line(&said, exit).unwrap_or_default());
        assert_eq!(exit, expected_exit, "{name}");
        assert_eq!(out.lines().filter(|line| line.contains("Jin was told to stop")).count(), 1, "{name}: {out}");
        assert_eq!(out.lines().filter(|line| line.contains(told)).count(), 1, "{name}: {out}");
        assert!(!out.lines().any(|line| line.starts_with("the bound passed")), "{name}: {out}");
        if told_last {
            assert_eq!(out.lines().rfind(|line| !line.is_empty()), Some(told), "{name}: {out}");
        }
    }
}
