// codechi:test zut
use crate::wide_reason::wide_reason;
use cjin_ting::{NotYetWhy::*, StopKind, TingError::*};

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
        (NotReady(cjin_ting::NotReady::Stopped(StopKind::Bound, "status was cut".into(), Some("index.state indexing".into()))),
            "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing."),
        (NotReady(cjin_ting::NotReady::Stopped(StopKind::Bound, "status was cut".into(), None)),
            "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state."),
        (NotReady(cjin_ting::NotReady::Stopped(StopKind::Told, "status was ended".into(), None)), "status was ended"),
        (Stopped(StopKind::Bound, "reach was cut".into()), "reach was cut"),
        (Stopped(StopKind::Told, "reach was ended".into()), "reach was ended"),
    ] {
        assert_eq!(wide_reason(&error, std::path::Path::new("/tmp/repo")), expected, "{error:?}");
    }
}
