// codechi:test zut
use crate::{at_bound, stopped_at_bound, Ended};
use std::time::Duration;

#[test]
fn distinguishes_build_and_listing_bounds_from_other_stops() {
    let ended = |bounded| Ended {
        status: None, bounded, cut: false, stdout: String::new(), stderr: String::new(),
        limit: Duration::from_secs(5), held: false, stop: None,
    }.output("x", "build-timeout").unwrap_err();
    let rows = [
        (ended(true), true),
        ("the Cargo build was stopped at the bound --within gave this invocation, with every process it \
          started. Give a larger --within, or none.".into(), true),
        (ended(false), false),
        ("x exited with exit status: 1:\nb".into(), false),
        ("1:the Cargo build failed : error: x was stopped at the bound --within gave this invocation".into(), false),
        (stopped_at_bound("t", Duration::from_secs(1)), true),
    ];
    for (message, expected) in rows {
        assert_eq!(at_bound(&message), expected, "{message}");
    }
}
