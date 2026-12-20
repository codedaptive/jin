// codechi:test zut
use crate::stop_ending::stop_ending;
use cjin_report::Report;

#[test]
fn stop_ending_distinguishes_stops_from_unreadiness() {
    for (reason, expected) in [
        ("status was stopped at the bound", Some("the bound passed before the first test could be launched; 0 test runs started. status was stopped at the bound")),
        ("ended because Jin was told to stop", Some("Jin was told to stop; 0 runs ended. Run the same command again to do the work. ended because Jin was told to stop")),
        ("was stopped at the bound because Jin was told to stop", Some("Jin was told to stop; 0 runs ended. Run the same command again to do the work. was stopped at the bound because Jin was told to stop")),
        ("Ting is still building its index", None),
    ] {
        let mut report = Report::default();
        report.not_run.push("old".into());
        assert_eq!(stop_ending(reason, &mut report), expected.is_some(), "{reason}");
        if let Some(message) = expected {
            assert_eq!(report.exit, 5, "{reason}");
            assert!(report.total_unknown, "{reason}");
            assert_eq!(report.not_run, [message], "{reason}");
        } else {
            assert_eq!(report.not_run, ["old"], "{reason}");
        }
    }
}
