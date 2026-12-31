use crate::{RunFault, StopKind};

#[test]
fn same_text_different_stops() {
    assert_ne!(RunFault::Stopped(StopKind::Ended, "x".into()), RunFault::Stopped(StopKind::Bound, "x".into()));
}
