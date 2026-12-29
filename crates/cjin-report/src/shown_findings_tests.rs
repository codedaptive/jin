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

macro_rules! held_rows {
    ($($name:ident: ($findings:expr, $held:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let findings: &[&str] = &$findings;
            let held: &[(usize, &str)] = &$held;
            let report = Report {
                exit: 5,
                unkept_line: Some("listing changed".into()),
                findings: findings.iter().map(|line| (*line).to_owned()).collect(),
                held_endings: held.iter().map(|(at, line)| (*at, (*line).to_owned())).collect(),
                ..Default::default()
            };
            let expected: &[&str] = &$expected;
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected);
        })+
    };
}

held_rows! {
    held_lines_keep_their_places: (["a", "b"], [(0, "first"), (1, "middle"), (2, "last")], ["first", "a", "middle", "b", "last"]),
    held_lines_in_one_slot_keep_their_order: (["a"], [(1, "one"), (1, "two")], ["a", "one", "two"]),
    held_line_without_findings_is_shown: ([], [(0, "only")], ["only"]),
    held_line_past_the_end_is_shown_last: (["a"], [(3, "late")], ["a", "late"]),
    only_a_body_is_filtered_as_the_unkept_line: (["a", "listing changed"], [(1, "listing changed")], ["a", "listing changed"]),
}
