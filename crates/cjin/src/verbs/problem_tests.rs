use super::problem;
use cjin_report::Report;

#[test]
fn only_allowed_findings_exit_one() {
    for (error, allow, expected) in [
        ("fault", true, 4), ("1:finding", true, 1), ("1:finding", false, 4), ("4:fault", true, 4),
    ] {
        assert_eq!(problem(Report::default(), error, false, allow), expected, "{error} allow={allow}");
    }
}
