// codechi:test zut
use super::saved;

#[test]
fn saved_requires_both_the_error_and_the_call_to_be_clear() {
    for (error, lost, expected) in [
        ("", false, true),
        ("store not ready, results not kept: r", false, false),
        ("", true, false),
    ] {
        assert_eq!(saved(error, lost), expected, "error={error:?} lost={lost}");
    }
}
