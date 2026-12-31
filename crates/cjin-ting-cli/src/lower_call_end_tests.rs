// codechi:test zut
use crate::CliTing;
use std::time::{Duration, Instant};

#[test]
fn keeps_the_earliest_end() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    for (name, calls, expected) in [
        ("first call", vec![late], late),
        ("then earlier", vec![late, early], early),
        ("then later", vec![early, late], early),
    ] {
        let ting = CliTing::new("ccting", "/r");
        for until in calls {
            ting.lower_call_end(until);
        }
        assert_eq!(*ting.call_end.lock().unwrap(), Some(expected), "{name}");
    }
}
