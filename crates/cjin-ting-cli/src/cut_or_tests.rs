// codechi:test zut
use crate::CliTing;
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

#[test]
fn answers_the_state_unless_the_bound_cut_it() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    for (name, deadline, expected) in [
        ("no deadline", None, NotReady::NoIndex),
        ("deadline first", Some(early), NotReady::StoppedAtBound),
        ("same moment", Some(late), NotReady::NoIndex),
    ] {
        let ting = CliTing::new("ccting", "/r").with_deadline(deadline);
        assert_eq!(ting.cut_or(Some(late), NotReady::NoIndex), expected, "{name}");
    }
}
