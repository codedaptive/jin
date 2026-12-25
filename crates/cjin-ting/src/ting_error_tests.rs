// codechi:test zut
use crate::{NotReady, TingError};

#[test]
fn fmt() {
    for (error, expected) in [
        (TingError::NothingIndexedUnder("src/x y".into()), "Ting has nothing indexed under src/x y."),
        (
            TingError::NotReady(NotReady::StoppedAtBound),
            "Ting is not ready: Ting was stopped at the call's --within bound; the same command asks again",
        ),
    ] {
        assert_eq!(error.to_string(), expected);
    }
}
