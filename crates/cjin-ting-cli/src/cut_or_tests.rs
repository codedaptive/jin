// codechi:test zut
use crate::CliTing;
use cjin_ting::{NotReady, StopKind};
use std::time::{Duration, Instant};

#[test]
fn answers_the_state_unless_the_bound_cut_it() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    for (name, deadline, expected) in [
        ("no deadline", None, NotReady::NoIndex),
        (
            "deadline first",
            Some(early),
            NotReady::Stopped(StopKind::Bound, "the call's --within bound passed; the same command asks again".into(), None),
        ),
        ("same moment", Some(late), NotReady::NoIndex),
    ] {
        let ting = CliTing::new("ccting", "/r").with_deadline(deadline);
        assert_eq!(ting.cut_or(Some(late), NotReady::NoIndex), expected, "{name}");
    }
}
