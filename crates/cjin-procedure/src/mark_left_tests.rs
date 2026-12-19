// codechi:test zut
use crate::mark_left::mark_left;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn only_existing_files_and_target_members() {
    for (left, expected) in [
        ("src/a", [ABSENT, "b", "c"]),
        ("src/", [ABSENT, ABSENT, "c"]),
        ("missing", ["a", "b", "c"]),
    ] {
        let mut files = BTreeMap::from([
            ("src/a".into(), "a".into()), ("src/sub/b".into(), "b".into()), ("src2/c".into(), "c".into()),
        ]);
        mark_left(&mut files, &BTreeSet::from([left.into()]));
        assert_eq!(files.into_values().collect::<Vec<_>>(), expected, "{left}");
    }
}
