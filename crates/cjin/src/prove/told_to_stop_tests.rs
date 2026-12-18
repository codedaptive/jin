use super::told_to_stop::told_to_stop;
use cjin_report::Report;

#[test]
fn a_stop_reports_the_number_of_runs_ended() {
    for (exit, ended, expected, count) in [(1, 2, 1, "2 runs"), (0, 0, 5, "0 runs")] {
        let mut report = Report { exit, ..Report::default() };
        told_to_stop(&mut report, ended);
        assert_eq!(report.exit, expected, "exit={exit}");
        assert!(report.findings.iter().any(|s| s.contains("cjin was told to stop:") && s.contains(count)));
    }
}
