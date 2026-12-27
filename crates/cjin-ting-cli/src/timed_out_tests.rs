// codechi:test zut
use crate::CliTing;
use cjin_ting::{NotReady, NotYetWhy, StopKind, TingError};
use std::time::{Duration, Instant};

#[test]
fn names_the_whole_seconds_waited_unless_cut() {
    let early = Instant::now();
    let late = early + Duration::from_secs(10);
    let silent = |seconds| TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(seconds) };
    let past = early - Duration::from_secs(1);
    let mut failures = Vec::new();
    for (name, deadline, until, waited, expected) in [
        ("part of a second", None, late, 1500, silent(2)),
        ("whole seconds", None, late, 3000, silent(3)),
        ("same moment", Some(late), late, 3000, silent(3)),
        (
            "deadline first",
            Some(early),
            late,
            3000,
            TingError::NotReady(NotReady::Stopped(StopKind::Bound, "the call's --within bound passed; the same command asks again".into(), None)),
        ),
        ("past until", None, past, 0, TingError::NotReady(NotReady::NotAsked)),
        ("past until and deadline tied", Some(past), past, 0, TingError::NotReady(NotReady::NotAsked)),
    ] {
        let ting = CliTing::new("ccting", "/r").with_deadline(deadline);
        let actual = ting.timed_out(Some(until), Duration::from_millis(waited));
        if actual != expected { failures.push((name, actual, expected)); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
