// codechi:test zit
use cjin_runner::note_stop_end;
use std::time::Instant;

#[test]
fn with_no_stop_requested_no_end_is_the_stops_and_none_is_counted() {
    for (name, seen, code, signal) in [
        ("seen failure", Some(Instant::now()), Some(1), None),
        ("seen success", Some(Instant::now()), Some(0), None),
        ("seen signal", Some(Instant::now()), None, Some(15)),
        ("seen without status", Some(Instant::now()), None, None),
        ("no end seen", None, None, None),
    ] {
        let before = cjin_runner::runs_ended();
        assert!(!note_stop_end(seen, code, signal), "{name}");
        assert_eq!(cjin_runner::runs_ended(), before, "{name}");
    }
}
