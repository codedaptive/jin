// codechi:test zut
use crate::{NotReady, StopKind, TingError};

#[test]
fn fmt() {
    for (error, expected) in [
        (TingError::NothingIndexedUnder("src/x y".into()), "Ting has nothing indexed under src/x y."),
        (
            TingError::NotReady(NotReady::Stopped(StopKind::Bound, "x".into(), None)),
            "Ting is not ready: Ting was stopped: x",
        ),
        (TingError::Stopped(StopKind::Told, "x".into()), "Ting was stopped: x"),
        (TingError::Stopped(StopKind::Bound, "x".into()), "Ting was stopped: x"),
    ] {
        assert_eq!(error.to_string(), expected);
    }
}
