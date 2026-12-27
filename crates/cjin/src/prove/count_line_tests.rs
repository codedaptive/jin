// codechi:test zut
use super::{count_line::count_line, ProveArgs};
use cjin_report::Report;

#[test]
fn count_line_only_on_exit_five_with_work_left_or_unknown() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    for (exit, remaining, total_unknown, expected) in [
        (5, 2, false, vec!["2 tests are left to run; repeat: cjin prove --level zut"]),
        (5, 0, true, vec!["how many tests are left to run is not yet known; repeat: cjin prove --level zut"]),
        (4, 2, false, vec![]),
        (5, 0, false, vec![]),
    ] {
        let mut report = Report { exit, remaining, total_unknown, ..Default::default() };
        count_line(&args, &mut report);
        assert_eq!(report.findings, expected, "exit={exit} remaining={remaining} total_unknown={total_unknown}");
    }
}
