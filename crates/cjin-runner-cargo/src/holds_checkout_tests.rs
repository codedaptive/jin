use super::holds_checkout;
use std::path::Path;

#[test]
fn holds_checkout_rows() {
    let top = Path::new("/trial/target-trial/ting");
    for (target, expected) in [
        ("/trial/target-trial", true),
        ("/trial/cargo-ting", false),
        ("/trial/target-trial/ting", true),
    ] {
        assert_eq!(holds_checkout(Path::new(target), top), expected, "{target}");
    }
}
