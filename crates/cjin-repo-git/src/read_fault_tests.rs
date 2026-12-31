// codechi:test zut
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn read_fault() {
    for (error, expected) in [
        (Failed("bad path".into()), Failed("ignored files: bad path".into())),
        (Failed("4:git missing".into()), Failed("4:git missing".into())),
        (Failed("1:failed".into()), Failed("1:failed".into())),
        (
            Failed("git ended because Jin was told to stop".into()),
            Failed("ignored files: git ended because Jin was told to stop".into()),
        ),
        (Stopped(Refused, "x".into()), Stopped(Refused, "x".into())),
        (Stopped(Ended, "x".into()), Stopped(Ended, "x".into())),
        (Stopped(Bound, "x".into()), Stopped(Bound, "x".into())),
    ] {
        assert_eq!(crate::read_fault("ignored files", error), expected);
    }
}
