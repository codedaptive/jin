// codechi:test zut
use crate::catch_up_error::CatchUpError;
use cjin_ting::TingError;

#[test]
fn behind_becomes_other_and_unchanged_is_kept() {
    for (error, expected) in [
        (CatchUpError::Behind("stale: a.rs".into()), TingError::Other("stale: a.rs".into())),
        (CatchUpError::Unchanged(TingError::NotFound), TingError::NotFound),
    ] {
        assert_eq!(TingError::from(error.clone()), expected, "{error:?}");
    }
}
