// codechi:test zut
use crate::stop_ending::stop_ending;
use cjin_report::Report;

#[test]
fn stop_ending_distinguishes_stops_from_unreadiness() {
    let mut wrong = Vec::new();
    for (reason, launched, expected) in [
        ("status was stopped at the bound", 0, Some(Err("4:the bound passed before the first test could be launched; 0 test runs started. status was stopped at the bound"))),
        ("ended because Jin was told to stop", 0, Some(Ok("Jin was told to stop; 1 run ended. Run the same command again to do the work. ended because Jin was told to stop"))),
        ("was stopped at the bound because Jin was told to stop", 0, Some(Ok("Jin was told to stop; 1 run ended. Run the same command again to do the work. was stopped at the bound because Jin was told to stop"))),
        ("Ting is still building its index", 0, None),
        ("Ting was stopped at the bound", 3, Some(Err("3 test runs started"))),
    ] {
        let mut report = Report::default();
        report.not_run.push("old".into());
        let actual = stop_ending(reason, &mut report, launched);
        let matches = match (&actual, expected) {
            (None, None) => true,
            (Some(Err(error)), Some(Err(message))) if launched > 0 => error.contains(message)
                && !error.contains("before the first test could be launched"),
            (Some(Err(error)), Some(Err(message))) => error == message,
            (Some(Ok(proved)), Some(Ok(message))) => proved.launched == 0 && proved.stopped == 1
                && report.exit == 5 && report.total_unknown && report.not_run == [message],
            _ => false,
        };
        if !matches {
            wrong.push(format!("{reason}: expected {expected:?}, got {actual:?}; exit {}; unknown {}; not_run {:?}", report.exit, report.total_unknown, report.not_run));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

