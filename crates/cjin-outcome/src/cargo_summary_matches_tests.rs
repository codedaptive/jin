// codechi:test zut
use super::cargo_summary_matches;

#[test]
fn the_summary_agrees_with_the_exit_and_the_counts() {
    for (row, code, summary, passed, failed, want) in [
        ("one pass", Some(0), "ok. 1 passed; 0 failed; 0 ignored", 1, 0, true),
        ("one fail", Some(101), "FAILED. 0 passed; 1 failed; 0 ignored", 0, 1, true),
        ("pass with exit 101", Some(101), "ok. 1 passed; 0 failed", 1, 0, false),
        ("fail with exit 0", Some(0), "FAILED. 0 passed; 1 failed", 0, 1, false),
        ("no exit", None, "ok. 1 passed; 0 failed", 1, 0, false),
        ("count differs", Some(0), "ok. 2 passed; 0 failed", 1, 0, false),
        ("word differs", Some(0), "FAILED. 1 passed; 0 failed", 1, 0, false),
    ] {
        assert_eq!(cargo_summary_matches(code, summary, passed, failed), want, "{row}");
    }
}
