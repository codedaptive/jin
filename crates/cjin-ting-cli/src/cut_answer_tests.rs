// codechi:test zut
use crate::{catch_up_error::CatchUpError, cut_answer::CutAnswer};
use cjin_ting::{NotReady, TingError};

#[test]
fn every_cut_is_stopped_at_the_bound() {
    assert_eq!(NotReady::cut(), NotReady::StoppedAtBound);
    assert_eq!(TingError::cut(), TingError::NotReady(NotReady::StoppedAtBound));
    assert_eq!(CatchUpError::cut(), CatchUpError::Unchanged(TingError::NotReady(NotReady::StoppedAtBound)));
}
