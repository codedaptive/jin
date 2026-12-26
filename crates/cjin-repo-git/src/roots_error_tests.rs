// codechi:test zut
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn roots_error() {
    for (error, expected) in [
        (Failed("missing HEAD".into()), Failed("missing HEAD. Commit once before proving.".into())),
        (Failed("4:git missing".into()), Failed("4:git missing".into())),
        (Failed("1:failed".into()), Failed("1:failed".into())),
        (
            Failed("git ended because Jin was told to stop".into()),
            Failed("git ended because Jin was told to stop. Commit once before proving.".into()),
        ),
        (Stopped(Refused, "x".into()), Stopped(Refused, "x".into())),
        (Stopped(Ended, "x".into()), Stopped(Ended, "x".into())),
        (Stopped(Bound, "x".into()), Stopped(Bound, "x".into())),
    ] {
        assert_eq!(crate::roots_error::roots_error(error), expected);
    }
}
