use super::Evaluator;
use cjin_rows::{Row, ABSENT, LIST};
use cjin_tree::CommitTree;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn unfiltered_git_listing_keeps_only_the_root_when_all_children_are_passed_over() {
    for (dir, path, expected) in [
        (".", "__pycache__/entry.pyc", "names:e3b0c44298fc1c149afbf4c8"),
        ("transient", "transient/.hidden/file", ABSENT),
    ] {
        let tree = CommitTree::from_paths([path.to_owned()].iter());
        let evaluator = Evaluator::with_visible(Path::new("/repo"), tree, &BTreeSet::new());
        assert_eq!(evaluator.hashed_now(&Row::new(LIST, dir, "")), expected, "{dir}");
    }
}
