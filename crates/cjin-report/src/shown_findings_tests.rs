// codechi:test zut
use crate::Report;

fn check(exit: i32, stop: Option<&str>, findings: &[&str], expected: &[&str]) {
    let report = Report {
        exit,
        stop_line: stop.map(str::to_owned),
        unkept_line: Some("listing changed".into()),
        findings: findings.iter().map(|line| (*line).to_owned()).collect(),
        ..Default::default()
    };
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected);
}

macro_rules! rows {
    ($($name:ident: ($exit:expr, $stop:expr, $findings:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($exit, $stop, $findings, $expected); })+
    };
}

rows! {
    unkept_is_ending: (5, None, &["before", "listing changed", "after"], &["before", "after"]),
    told_stop_is_ending: (5, Some("Jin was told to stop"), &["before", "listing changed", "after"], &["before", "listing changed", "after"]),
    bound_stop_is_ending: (5, Some("the bound passed"), &["before", "listing changed", "after"], &["before", "listing changed", "after"]),
    tool_fault_is_ending: (4, None, &["before", "listing changed", "after"], &["before", "listing changed", "after"]),
}
