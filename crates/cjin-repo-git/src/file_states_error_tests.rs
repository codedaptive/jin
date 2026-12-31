// codechi:test zut
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn file_states_error() {
    for (error, expected) in [
        (Failed("bad revision".into()), Failed("v1 is not a revision here (bad revision).".into())),
        (Failed("4:git missing".into()), Failed("4:git missing".into())),
        (Failed("1:failed".into()), Failed("1:failed".into())),
        (
            Failed("git ended because Jin was told to stop".into()),
            Failed("v1 is not a revision here (git ended because Jin was told to stop).".into()),
        ),
        (Stopped(Refused, "x".into()), Stopped(Refused, "x".into())),
        (Stopped(Ended, "x".into()), Stopped(Ended, "x".into())),
        (Stopped(Bound, "x".into()), Stopped(Bound, "x".into())),
    ] {
        assert_eq!(crate::file_states_error::file_states_error("v1", error), expected);
    }
}
