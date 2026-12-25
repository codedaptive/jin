// codechi:test zut
use crate::CliTing;
use std::time::{Duration, Instant};

#[test]
fn cuts_only_strictly_before_the_waits_own_end() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    for (name, deadline, own_end, expected) in [
        ("no deadline", None, Some(late), false),
        ("deadline first", Some(early), Some(late), true),
        ("same moment", Some(late), Some(late), false),
        ("own end first", Some(late), Some(early), false),
        ("no own end", Some(late), None, true),
    ] {
        assert_eq!(CliTing::new("ccting", "/r").with_deadline(deadline).within_cut(own_end), expected, "{name}");
    }
}
