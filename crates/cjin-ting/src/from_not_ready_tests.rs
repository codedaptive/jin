// codechi:test zut
use crate::{NotReady, StopKind, TingError};

#[test]
fn from() {
    for (reason, expected) in [
        (NotReady::Stopped(StopKind::Told, "x".into(), None), TingError::Stopped(StopKind::Told, "x".into())),
        (NotReady::Stopped(StopKind::Bound, "x".into(), None), TingError::NotReady(NotReady::Stopped(StopKind::Bound, "x".into(), None))),
        (NotReady::Stale("a.rs".into()), TingError::NotReady(NotReady::Stale("a.rs".into()))),
        (NotReady::Silent(3), TingError::NotReady(NotReady::Silent(3))),
    ] {
        assert_eq!(TingError::from(reason), expected);
    }
}
