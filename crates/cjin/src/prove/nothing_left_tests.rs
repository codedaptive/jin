use super::nothing_left::nothing_left;
use cjin_report::{BoundLeft, Report};

#[test]
fn nothing_is_left_only_when_no_test_remains_and_the_bound_left_nothing() {
    let mut failures = Vec::new();
    for (remaining, total_unknown, bound_left, expected) in [
        (0, false, BoundLeft::default(), true),
        (0, true, BoundLeft::default(), true),
        (0, false, BoundLeft { roots: vec!["py:b".into()], tests: vec![] }, false),
        (0, false, BoundLeft { roots: vec![], tests: vec!["py:z/test_b.py::test_b".into()] }, false),
        (2, false, BoundLeft::default(), false),
    ] {
        let report = Report { remaining, total_unknown, bound_left, ..Report::default() };
        let actual = nothing_left(&report);
        if actual != expected {
            failures.push(format!("remaining={remaining} total_unknown={total_unknown} bound_left={:?}: expected {expected}, got {actual}", report.bound_left));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
