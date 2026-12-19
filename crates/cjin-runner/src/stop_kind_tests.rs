use crate::{refused_by_stop, stop_kind, stopped_at_bound, told_to_stop, StopKind};
use std::time::Duration;

#[test]
fn stop_kind_distinguishes_refusal_from_interruption() {
    for (message, expected) in [
        (told_to_stop("x"), Some(StopKind::Ended)),
        (refused_by_stop("x"), Some(StopKind::Refused)),
        (format!("1:{}", told_to_stop("x")), None),
        (stopped_at_bound("x", Duration::from_secs(1)), None),
        ("4:tool fault".into(), None),
    ] {
        assert_eq!(stop_kind(&message), expected, "{message}");
    }
}
