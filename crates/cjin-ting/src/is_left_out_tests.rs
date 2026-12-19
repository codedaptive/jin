// codechi:test zut
use crate::is_left_out::is_left_out;
use std::collections::BTreeSet;

#[test]
fn is_left_out_cases() {
    let left_out = BTreeSet::from(["skip.rs".into(), "other".into()]);
    for (path, expected) in [
        ("skip.rs", true),
        ("other/a.rs", true),
        ("other/deep/x.rs", true),
        ("others/b.rs", false),
        ("a.rs", false),
        ("other", true),
        ("sk", false),
    ] {
        assert_eq!(is_left_out(path, &left_out), expected, "{path:?}");
    }
}
