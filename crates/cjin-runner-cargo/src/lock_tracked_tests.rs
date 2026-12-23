use super::lock_tracked;
use std::{collections::BTreeSet, path::Path};

#[test]
fn only_the_workspace_lock_in_git_counts() {
    let top = Path::new("/imaginary/repo");
    for (workspace, tracked, expected) in [
        ("", "Cargo.lock", true),
        ("crates/sample", "crates/sample/Cargo.lock", true),
        ("sample", "Cargo.lock", false),
        ("deleted", "deleted/Cargo.lock", true),
    ] {
        let files = BTreeSet::from([tracked.to_owned()]);
        assert_eq!(lock_tracked(top, &files, &top.join(workspace)), expected, "{workspace}");
    }
}
