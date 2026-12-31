use crate::SlowerReason::*;

#[test]
fn word() {
    for (reason, expected) in [
        (TingNotReady, "ting-not-ready"),
        (StoreUnusable, "store-unusable"),
        (Untraced, "untraced"),
        (CheckDeadline, "check-deadline"),
    ] {
        assert_eq!(reason.word(), expected, "{reason:?}");
    }
}
