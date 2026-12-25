// codechi:test zut
use crate::CliTing;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::time::{Duration, Instant};

#[test]
fn names_the_whole_seconds_waited_unless_cut() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    let silent = |seconds| TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(seconds) };
    for (name, deadline, waited, expected) in [
        ("part of a second", None, 1500, silent(2)),
        ("whole seconds", None, 3000, silent(3)),
        ("same moment", Some(late), 3000, silent(3)),
        ("deadline first", Some(early), 3000, TingError::NotReady(NotReady::StoppedAtBound)),
    ] {
        let ting = CliTing::new("ccting", "/r").with_deadline(deadline);
        assert_eq!(ting.timed_out(Some(late), Duration::from_millis(waited)), expected, "{name}");
    }
}
