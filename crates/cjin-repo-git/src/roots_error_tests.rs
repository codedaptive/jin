// codechi:test zut
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn roots_error() {
    for (error, expected) in [
        (Failed("missing HEAD".into()), Failed("4:missing HEAD; HEAD's history cannot be read\ntool fault: git; slower path: the same command once git answers".into())),
        (Failed("4:git missing".into()), Failed("4:git missing".into())),
        (Failed("1:failed".into()), Failed("1:failed".into())),
        (
            Failed("git ended because Jin was told to stop".into()),
            Failed("4:git ended because Jin was told to stop; HEAD's history cannot be read\ntool fault: git; slower path: the same command once git answers".into()),
        ),
        (Stopped(Refused, "x".into()), Stopped(Refused, "x".into())),
        (Stopped(Ended, "x".into()), Stopped(Ended, "x".into())),
        (Stopped(Bound, "x".into()), Stopped(Bound, "x".into())),
    ] {
        assert_eq!(crate::roots_error::roots_error(error), expected);
    }
}
