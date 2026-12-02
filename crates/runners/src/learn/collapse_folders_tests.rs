use std::collections::BTreeSet;

use super::collapse_folders;

#[test]
fn collapse_folders_uses_the_highest_fully_read_ancestor() {
    let rows: &[(&[&str], &[&str], &[&str])] = &[
        (&["fixtures/a", "fixtures/b"], &["fixtures/a", "fixtures/b"], &["fixtures"]),
        (&["fixtures/a", "fixtures/b"], &["fixtures/a", "fixtures/b", "fixtures/c"], &["fixtures/a", "fixtures/b"]),
        (&["data/x/1", "data/x/2"], &["data/x/1", "data/x/2", "data/y/3"], &["data/x"]),
        (&["a/b/c"], &["a/b/c"], &["a"]),
        (&["README"], &["README", "src/lib.rs"], &["README"]),
    ];
    for (files, tracked, expected) in rows {
        let files: BTreeSet<String> = files.iter().map(|path| (*path).into()).collect();
        let tracked: BTreeSet<String> = tracked.iter().map(|path| (*path).into()).collect();
        let expected: Vec<String> = expected.iter().map(|path| (*path).into()).collect();
        assert_eq!(collapse_folders(&files, &tracked), expected, "files={files:?}, tracked={tracked:?}");
    }
}
