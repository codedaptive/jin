// codechi:test zut
use crate::wide_reason::{not_ready_reason, wide_reason};
use cjin_ting::{NotYetWhy::*, TingError::*};

#[test]
fn not_ready_without_recovery_advice() {
    use cjin_ting::NotReady;
    for (reason, expected) in [
        (NotReady::Missing, "Ting is not installed"),
        (NotReady::TooOld("0.8".into()), "Ting 0.8 is too old"),
        (NotReady::NoIndex, "Ting has no index of this folder"),
        (NotReady::Silent(10), "Ting did not answer within 10 s"),
        (NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial"),
    ] {
        assert_eq!(not_ready_reason(&reason), expected, "{reason:?}");
    }
}

#[test]
fn reasons_without_recovery_advice() {
    let pending = |why| NotYet { folder: "work".into(), why };
    for (error, expected) in [
        (NotFound, "Ting is not installed"),
        (NotReady(cjin_ting::NotReady::Missing), "Ting is not installed"),
        (NoIndex("repo".into()), "Ting has no index of repo"),
        (TooOld("0.8".into()), "Ting 0.8 is too old"),
        (pending(Building), "Ting is still building its index of work"),
        (pending(Queued(3)), "Ting has the index of work queued at place 3"),
        (pending(Silent(30)), "Ting did not answer within 30 s about work"),
        (Other("invalid JSON".into()), "invalid JSON"),
    ] {
        assert_eq!(wide_reason(&error), expected, "{error:?}");
    }
}
