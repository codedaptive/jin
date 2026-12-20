// codechi:test zut
use super::BuildDeadline;
use std::time::{Duration, Instant};

#[test]
fn retries_share_the_first_build_deadline() {
    let start = Instant::now();
    for (elapsed, bounded, remaining, expected_bound) in [
        (0, false, 300, false),
        (120, false, 180, false),
        (300, false, 0, false),
        (400, false, 0, false),
        (120, true, 180, true),
        (400, true, 0, true),
    ] {
        let deadline = BuildDeadline::new(start, (Duration::from_secs(300), bounded));
        assert_eq!(deadline.left(start + Duration::from_secs(elapsed)),
            (Duration::from_secs(remaining), expected_bound), "elapsed={elapsed}, bounded={bounded}");
        if remaining == 0 && !bounded {
            let text = deadline.stopped_text("retry");
            assert!(text.contains("300 s deadline"), "elapsed={elapsed}: {text}");
            assert!(!text.contains(" 0 s deadline"), "elapsed={elapsed}: {text}");
        }
    }
}
