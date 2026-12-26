// codechi:test zut
use super::told_on_error::told_on_error;
use cjin_report::{Report, StopKind};

#[test]
fn an_error_s_told_line_ends_an_exit_5_and_goes_in_findings_otherwise() {
    let told = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let repeat = "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.";
    for (exit, findings, stop_line) in [(1, vec![told], None), (5, vec![], Some(repeat))] {
        let mut report = Report { exit, ..Report::default() };
        told_on_error(&mut report, exit, Some(told.to_owned()));
        assert_eq!(report.findings, findings, "exit {exit}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "exit {exit}");
        assert_eq!(report.exit, exit, "exit {exit}");
        assert_eq!(report.stop_kind, std::collections::BTreeSet::from([StopKind::Told]), "exit {exit}");
    }
}
