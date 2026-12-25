// codechi:test zut
use crate::CliTing;
use std::time::{Duration, Instant};

#[test]
fn ends_at_the_earlier_of_until_and_deadline() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    for (name, deadline, until, expected) in [
        ("no deadline", None, late, late),
        ("deadline first", Some(early), late, early),
        ("until first", Some(late), early, early),
    ] {
        assert_eq!(CliTing::new("ccting", "/r").with_deadline(deadline).within(until), expected, "{name}");
    }
}
