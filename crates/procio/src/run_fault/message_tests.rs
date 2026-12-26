use crate::{RunFault, StopKind};

#[test]
fn message_borrows_the_display_text() {
    for fault in [RunFault::Stopped(StopKind::Bound, "x".into()), RunFault::Failed("x".into())] {
        assert_eq!(fault.message(), "x", "{fault:?}");
    }
}
