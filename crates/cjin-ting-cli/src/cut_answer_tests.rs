// codechi:test zut
use crate::{catch_up_error::CatchUpError, cut_answer::CutAnswer};
use cjin_ting::{NotReady, StopKind, TingError};

#[test]
fn every_cut_is_stopped_at_the_bound() {
    let text = || "the call's --within bound passed; the same command asks again".to_string();
    assert_eq!(NotReady::cut(), NotReady::Stopped(StopKind::Bound, text(), None));
    assert_eq!(TingError::cut(), TingError::NotReady(NotReady::Stopped(StopKind::Bound, text(), None)));
    assert_eq!(CatchUpError::cut(), CatchUpError::Unchanged(TingError::NotReady(NotReady::Stopped(StopKind::Bound, text(), None))));
}

#[test]
fn every_told_stop_keeps_its_kind_and_wait_message() {
    let text = || "the wait for Ting was ended because Jin was told to stop; the same command asks again".to_string();
    assert_eq!(NotReady::told(), NotReady::Stopped(StopKind::Told, text(), None));
    assert_eq!(TingError::told(), TingError::Stopped(StopKind::Told, text()));
    assert_eq!(CatchUpError::told(), CatchUpError::Unchanged(TingError::Stopped(StopKind::Told, text())));
}
