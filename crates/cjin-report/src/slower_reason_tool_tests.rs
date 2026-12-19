use crate::SlowerReason::*;

#[test]
fn tool() {
    for (reason, expected) in [
        (TingNotReady, "ccting"),
        (StoreUnusable, "ccjin"),
        (Untraced, "ccjin"),
        (CheckDeadline, "ccjin"),
    ] {
        assert_eq!(reason.tool(), expected, "{reason:?}");
    }
}
