use super::slow_line;
use std::time::Duration;

#[test]
fn names_the_file_and_truncates_elapsed_seconds() {
    for (millis, expected) in [
        (30_000, "ccjin: tests/test_a.py still running after 30 s"),
        (61_900, "ccjin: tests/test_a.py still running after 61 s"),
        (240_000, "ccjin: tests/test_a.py still running after 240 s"),
    ] {
        assert_eq!(slow_line("tests/test_a.py", Duration::from_millis(millis)), expected, "{millis} ms");
    }
}
