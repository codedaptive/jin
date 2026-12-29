// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use cjin_report::{Report, StopKind};
use std::sync::atomic::AtomicBool;

const TOLD_BARE: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";
const TOLD_REPEAT: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

#[test]
fn proven_in_stops_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, level) in [("declared level", "zut")] {
        let mut ctx = unresolved(temp.path());
        ctx.config.levels = vec![level.into()];
        let mut report = Report::default();
        assert_eq!(super::proven_in(ctx, level.into(), None, &mut report), Err(unresolved_fault().into()), "{case}");
        assert!(report.ran.is_empty(), "{case}");
    }
}

#[test]
fn proven_told_to_stop_says_the_told_line_once() {
    for (name, report, expected_exit, told, told_last) in [
        (
            "core told ending",
            Report { exit: 5, stop_line: Some(TOLD_REPEAT.into()), stop_kind: [StopKind::Told].into(), ..Report::default() },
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
        let out = format!("{}{}", super::said_text(&report, false, &said), crate::stopped_line::stopped_line(&said, exit, 0, None).unwrap_or_default());
        assert_eq!(exit, expected_exit, "{name}");
        assert_eq!(out.lines().filter(|line| line.contains("Jin was told to stop")).count(), 1, "{name}: {out}");
        assert_eq!(out.lines().filter(|line| line.contains(told)).count(), 1, "{name}: {out}");
        assert!(!out.lines().any(|line| line.starts_with("the bound passed")), "{name}: {out}");
        if told_last {
            assert_eq!(out.lines().rfind(|line| !line.is_empty()), Some(told), "{name}: {out}");
        }
        if expected_exit != 5 {
            assert!(!out.contains("Repeat the same command."), "{name}: {out}");
        }
    }
}
