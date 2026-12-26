// codechi:test zut
use crate::ending_said::ending_said;
use cjin_report::Report;
use std::sync::atomic::{AtomicBool, Ordering};

const TOLD_BARE: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";
const TOLD_REPEAT: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

#[test]
fn ending_said_marks_the_stop_said_when_the_report_ends_told() {
    for (name, report, expected) in [
        ("told stop line", Report { stop_line: Some(TOLD_REPEAT.into()), ..Report::default() }, true),
        ("told finding", Report { findings: vec![TOLD_BARE.into()], ..Report::default() }, true),
        ("no ending", Report::default(), false),
        (
            "bound ending",
            Report { stop_line: Some("the bound passed; roots not listed: py:b.".into()), ..Report::default() },
            false,
        ),
    ] {
        let said = AtomicBool::new(false);
        ending_said(&report, &said);
        assert_eq!(said.load(Ordering::Relaxed), expected, "{name}");
    }
}
