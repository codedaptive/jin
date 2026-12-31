// codechi:test zut
use crate::is_left_out;
use std::collections::BTreeSet;

#[test]
fn is_left_out_rows() {
    let excluded = BTreeSet::from(["gen".into(), "vendor/b.rs".into()]);
    for (left_out, path, expected) in [
        (&excluded, "gen", true),
        (&excluded, "gen/a.rs", true),
        (&excluded, "gen/sub/b.rs", true),
        (&excluded, "vendor/b.rs", true),
        (&excluded, "vendor/c.rs", false),
        (&excluded, "general/a.rs", false),
        (&excluded, "src/gen/a.rs", false),
        (&BTreeSet::new(), "gen/a.rs", false),
    ] {
        assert_eq!(is_left_out(path, left_out), expected, "{path} in {left_out:?}");
    }
}
