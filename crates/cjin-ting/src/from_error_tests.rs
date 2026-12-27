// codechi:test zut
use crate::{NotReady, NotYetWhy, StopKind, TingError};
use std::time::Duration;

#[test]
fn from_error() {
    for (error, expected) in [
        (TingError::NotFound, NotReady::Missing),
        (TingError::NoIndex("/r".into()), NotReady::NoIndex),
        (
            TingError::NothingIndexedUnder("crates/a".into()),
            NotReady::Failed("Ting has nothing indexed under crates/a.".into()),
        ),
        (TingError::TooOld("1.0.0".into()), NotReady::TooOld("1.0.0".into())),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(3) }, NotReady::Silent(7)),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Building }, NotReady::NotYet(NotYetWhy::Building)),
        (TingError::NotReady(NotReady::Stale("a.rs".into())), NotReady::Stale("a.rs".into())),
        (TingError::NotReady(NotReady::NotAsked), NotReady::NotAsked),
        (
            TingError::NotReady(NotReady::Stopped(StopKind::Bound, "x".into(), None)),
            NotReady::Stopped(StopKind::Bound, "x".into(), None),
        ),
        (TingError::Stopped(StopKind::Told, "x".into()), NotReady::Stopped(StopKind::Told, "x".into(), None)),
        (TingError::Stopped(StopKind::Bound, "x".into()), NotReady::Stopped(StopKind::Bound, "x".into(), None)),
        (TingError::Other("busy".into()), NotReady::Failed("busy".into())),
    ] {
        assert_eq!(NotReady::from_error(error, Duration::from_secs(7)), expected);
    }
}
