use super::nothing_left::nothing_left;
use cjin_report::Report;

#[test]
fn nothing_is_left_only_when_the_total_is_known_and_no_test_remains() {
    for (remaining, total_unknown, expected) in [(0, false, true), (0, true, false), (2, false, false)] {
        let report = Report { remaining, total_unknown, ..Report::default() };
        assert_eq!(nothing_left(&report), expected, "remaining={remaining} total_unknown={total_unknown}");
    }
}
