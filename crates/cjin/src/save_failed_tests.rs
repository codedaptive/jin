// codechi:test zut
use super::save_failed;

#[test]
fn only_an_explicit_failed_save_counts() {
    for (kept, failed) in [(Some(false), true), (Some(true), false), (None, false)] {
        assert_eq!(save_failed(kept), failed, "{kept:?}");
    }
}
