// codechi:test zut
use crate::told_stop::told_stop;
use cjin_report::Report;

#[test]
fn a_told_exit_5_ends_on_its_last_finding() {
    let told = "cjin was told to stop: it ended 1 run and launched nothing more. Repeat the same command.";
    let core = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    for (row, exit, stop_line, findings, stop_after) in [
        ("exit 5, no stop line", 5, None, vec!["x"], Some(told)),
        ("exit 5, stop line set", 5, Some(core), vec!["x", told], Some(core)),
        ("exit 4", 4, None, vec!["x", told], None),
        ("exit 1", 1, None, vec!["x", told], None),
    ] {
        let mut report = Report {
            exit, stop_line: stop_line.map(str::to_owned),
            findings: ["x", told].map(str::to_owned).to_vec(), ..Report::default()
        };
        told_stop(&mut report);
        assert_eq!(report.findings, findings, "{row}");
        assert_eq!(report.stop_line.as_deref(), stop_after, "{row}");
        assert_eq!(report.exit, exit, "{row}");
    }
}
