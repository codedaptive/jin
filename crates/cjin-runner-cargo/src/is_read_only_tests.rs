// codechi:test zut
use crate::call_store::fixture::{with_read_only_reads, with_reads};

#[test]
fn is_read_only() {
    for (case, actual, expected) in [
        ("default", with_reads(Ok(None), |cargo| cargo.is_read_only()), false),
        ("read_only", with_read_only_reads(Ok(None), |cargo| cargo.is_read_only()), true),
    ] {
        assert_eq!(actual, expected, "{case}");
    }
}
