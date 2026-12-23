// codechi:test zut
use crate::stop::Stop;
use crate::stop_ending::stop_ending;
use cjin_report::Report;

#[test]
fn stop_keeps_prior_faults_in_order() {
    let listing = cjin_cases::ToolFault::new("listing-timeout", "retry listing");
    let progress = cjin_cases::ToolFault::new("no-progress", "a longer --within, or none");
    for (stop, expected) in [
        (Stop::Bound, vec![listing.clone(), progress]),
        (Stop::Told, vec![listing.clone()]),
    ] {
        let mut report = Report { faults: vec![listing.clone()], ..Report::default() };
        assert!(stop_ending(Some(stop), "placement stopped", &mut report));
        assert_eq!(report.faults, expected);
    }
}

#[test]
fn stop_ending_distinguishes_stops_from_unreadiness() {
    let mut bounded = Report { total_unknown: true, not_run: vec!["old".into()], ..Report::default() };
    assert!(stop_ending(Some(Stop::Bound), "status was stopped at the bound", &mut bounded));
    assert_eq!(bounded.exit, 4);
    assert_eq!(bounded.faults, [cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")]);
    assert_eq!(bounded.refusal.as_deref(), Some("the bound passed before the first test could be launched; 0 test runs started. status was stopped at the bound\ntool fault: no-progress; slower path: a longer --within, or none"));
    assert!(!bounded.total_unknown);
    assert!(bounded.not_run.is_empty());
    for (stop, reason, expected) in [
        (Some(Stop::Told), "ended because Jin was told to stop", Some("Jin was told to stop; 0 runs ended. Run the same command again to do the work. ended because Jin was told to stop")),
        (Some(Stop::Told), "was stopped at the bound because Jin was told to stop", Some("Jin was told to stop; 0 runs ended. Run the same command again to do the work. was stopped at the bound because Jin was told to stop")),
        (None, "Ting is still building its index", None),
        (None, "ended because Jin was told to stop", None),
    ] {
        let mut report = Report::default();
        report.not_run.push("old".into());
        assert_eq!(stop_ending(stop, reason, &mut report), expected.is_some(), "{reason}");
        assert_eq!(report.stop_line.as_deref(), expected, "{reason}");
        if expected.is_some() {
            assert_eq!(report.exit, 5, "{reason}");
            assert!(report.total_unknown, "{reason}");
            assert!(report.not_run.is_empty(), "{reason}");
        } else {
            assert_eq!(report.not_run, ["old"], "{reason}");
        }
    }
}
