use super::told_to_stop::told_to_stop;
use cjin_report::Report;

#[test]
fn a_stop_reports_the_count_and_preserves_finished_or_failed_work() {
    for (exit, remaining, expected) in [
        (0, 0, 0), (0, 2, 5), (1, 2, 1), (3, 0, 5), (4, 0, 5), (5, 2, 5),
    ] {
        let mut report = Report { exit, remaining, ..Report::default() };
        told_to_stop(&mut report, 2);
        assert_eq!(report.exit, expected, "exit={exit} remaining={remaining}");
        assert!(report.findings.iter().any(|s| s.contains("told to stop") && s.contains("2 runs")));
    }
}
