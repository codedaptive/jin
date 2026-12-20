// codechi:test zut
use crate::mark_left::mark_left;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn only_left_out_node_files_are_marked() {
    let left_out = BTreeSet::from(["src/a".into(), "src/sub/b".into(), "src2/c".into(), "missing".into()]);
    let folders = BTreeSet::from(["src/sub".into()]);
    for (left, expected) in [
        ("src/a", [ABSENT, "present", "b", "untracked", "c"]),
        ("src/present", ["a", "present", "b", "untracked", "c"]),
        ("src/sub/untracked", ["a", "present", "b", "untracked", "c"]),
        ("src/sub", ["a", "present", ABSENT, "untracked", "c"]),
        ("src/", [ABSENT, "present", ABSENT, "untracked", "c"]),
        ("src", ["a", "present", "b", "untracked", "c"]),
        ("missing", ["a", "present", "b", "untracked", "c"]),
    ] {
        let mut files = BTreeMap::from([
            ("src/a".into(), "a".into()), ("src/present".into(), "present".into()),
            ("src/sub/b".into(), "b".into()), ("src/sub/untracked".into(), "untracked".into()),
            ("src2/c".into(), "c".into()),
        ]);
        mark_left(&mut files, &BTreeSet::from([left.into()]), &left_out, &folders);
        assert_eq!(files.into_values().collect::<Vec<_>>(), expected, "{left}");
    }
}
