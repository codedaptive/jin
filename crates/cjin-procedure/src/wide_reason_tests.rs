// codechi:test zut
use crate::wide_reason::wide_reason;
use cjin_ting::{NotYetWhy::*, TingError::*};

#[test]
fn reasons_without_recovery_advice() {
    let pending = |why| NotYet { folder: "work".into(), why };
    for (error, expected) in [
        (NotFound, "Ting is not installed"),
        (NoIndex("repo".into()), "Ting has no index of repo"),
        (NothingIndexedUnder("crates/a".into()), "Ting has nothing indexed under crates/a"),
        (TooOld("0.8".into()), "Ting 0.8 is too old"),
        (pending(Building), "Ting is still building its index of work"),
        (pending(Queued(3)), "Ting has the index of work queued at place 3"),
        (pending(Silent(30)), "Ting did not answer within 30 s about work"),
        (Other("invalid JSON".into()), "invalid JSON"),
        (NotReady(cjin_ting::NotReady::StoppedAtBound), "Ting was stopped at the call's --within bound; the same command asks again"),
    ] {
        assert_eq!(wide_reason(&error), expected, "{error:?}");
    }
}
