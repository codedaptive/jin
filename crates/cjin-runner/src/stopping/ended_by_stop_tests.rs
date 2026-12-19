use crate::{ended_by_stop, stopped_at_bound, told_to_stop};
use std::time::Duration;

#[test]
fn ended_by_stop_knows_only_the_stop_message() {
    let rows = [
        (told_to_stop("p:example"), true),
        (format!("1:{}", told_to_stop("cargo build")), false),
        (format!("4:{}", told_to_stop("cargo build")), true),
        (stopped_at_bound("p:example", Duration::from_secs(3)), false),
        ("cargo build exited with exit status: 101".to_string(), false),
        (String::new(), false),
    ];
    for (message, expected) in rows {
        assert_eq!(ended_by_stop(&message), expected, "{message}");
    }
}
