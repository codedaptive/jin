// codechi:test zut
use crate::stop::Stop;
use crate::stop_ending::stop_ending;
use cjin_report::Report;

#[test]
fn stop_ending_distinguishes_stops_from_unreadiness() {
    for (stop, reason, expected) in [
        (Some(Stop::Bound), "status was stopped at the bound", Some(Err("4:the bound passed before the first test could be launched; 0 test runs started. status was stopped at the bound"))),
        (Some(Stop::Told), "ended because Jin was told to stop", Some(Ok("Jin was told to stop; 0 runs ended. Run the same command again to do the work. ended because Jin was told to stop"))),
        (Some(Stop::Told), "was stopped at the bound because Jin was told to stop", Some(Ok("Jin was told to stop; 0 runs ended. Run the same command again to do the work. was stopped at the bound because Jin was told to stop"))),
        (None, "Ting is still building its index", None),
        (None, "ended because Jin was told to stop", None),
    ] {
        let mut report = Report::default();
        report.not_run.push("old".into());
        match (stop_ending(stop, reason, &mut report), expected) {
            (None, None) => (),
            (Some(Err(error)), Some(Err(message))) => assert_eq!(error, message),
            (Some(Ok(proved)), Some(Ok(message))) => {
                assert_eq!(proved.launched, 0);
                assert_eq!(report.exit, 5);
                assert!(report.total_unknown);
                assert!(report.stopped);
                assert_eq!(report.not_run, [message]);
            }
            (actual, expected) => panic!("{reason}: expected {expected:?}, got {actual:?}"),
        }
    }
}
