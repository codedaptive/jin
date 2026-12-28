// codechi:test zut
use super::*;
use crate::{ENV, OUT};

#[test]
fn reads_of_left_out_paths() {
    let tracked = BTreeSet::from(["a/b/x", "a/b/sub/y", "a/bc/x"].map(String::from));
    let left = BTreeSet::from(["a/b/x", "a/b/sub/y", "empty/untracked"].map(String::from));
    for (kind, name, hash, omitted, expected) in [
        (WT, "a/b/x", "hash", &left, true),
        (STAT, "a/b/x", "f", &left, true),
        (LIST, "a/b/x", "-", &left, true),
        (WT, "a/bc/x", "hash", &left, false),
        (STAT, "a/bc/x", "f", &left, false),
        (LIST, "a/b", "hash", &left, true),
        (STAT, "a/b", "d", &left, true),
        (WT, "a/b", "-", &left, true),
        (LIST, ".", "hash", &tracked, true),
        (LIST, "", "hash", &tracked, false),
        (LIST, "", "hash", &left, false),
        (LIST, "a", "hash", &left, false),
        (LIST, "empty", "-", &left, false),
        (WT, "a/b/x", "-", &left, true),
        (OUT, "a/b/x", "hash", &left, false),
        (ENV, "a/b/x", "hash", &left, false),
    ] {
        let row = Row::new(kind, name, hash);
        assert_eq!(left_out_read(&row, omitted, &tracked), expected, "{row:?}");
    }
}
