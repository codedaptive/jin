// codechi:test zut
use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::{NotReady, TingError};

#[test]
fn behind_is_not_ready_and_unchanged_is_kept() {
    for (error, expected) in [
        (CatchUpError::Behind("a.rs".into()), TingError::NotReady(NotReady::Stale("a.rs".into()))),
        (CatchUpError::Unchanged(TingError::NotFound), TingError::NotFound),
    ] {
        assert_eq!(CliTing::new("ccting", "/r").stale_listing(error.clone()), expected, "{error:?}");
    }
}
