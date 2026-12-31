// codechi:test zut
use crate::told_stop::told_stop;
use cjin_report::Report;

#[test]
fn a_told_exit_5_ends_on_its_newly_held_told_line() {
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.";
    let core = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    for (row, exit, stop_line, held, held_after, stop_after) in [
        ("exit 5, no stop line", 5, None, vec![told], vec![], Some(told)),
        ("exit 5, nothing held", 5, None, vec![], vec![], None),
        ("exit 5, stop line set", 5, Some(core), vec![told], vec![told], Some(core)),
        ("exit 4", 4, None, vec![told], vec![told], None),
        ("exit 1", 1, None, vec![told], vec![told], None),
    ] {
        let mut report = Report {
            exit, stop_line: stop_line.map(str::to_owned), findings: vec!["x".to_owned()], ..Report::default()
        };
        for line in held {
            report.hold_ending(line.to_owned());
        }
        told_stop(&mut report);
        assert_eq!(report.findings, ["x"], "{row}");
        assert_eq!(report.held_endings.iter().map(|(_, line)| line.as_str()).collect::<Vec<_>>(), held_after, "{row}");
        assert_eq!(report.stop_line.as_deref(), stop_after, "{row}");
        assert_eq!(report.exit, exit, "{row}");
    }
}
