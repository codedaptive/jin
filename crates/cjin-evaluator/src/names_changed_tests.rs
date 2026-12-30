use super::{listed_without, Evaluator};
use cjin_rows::{Row, ABSENT, LIST};
use cjin_tree::CommitTree;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn unfiltered_git_listing_is_absent_after_the_trace_excludes_the_last_kept_name() {
    let paths = ["transient/out".to_owned(), "transient/__pycache__/entry.pyc".to_owned()];
    let evaluator = Evaluator::with_visible(Path::new("/repo"), CommitTree::from_paths(paths.iter()), &BTreeSet::new());
    let row = Row::new(LIST, "transient", ABSENT);
    let own = BTreeSet::from([PathBuf::from("/repo/transient/out")]);
    assert_eq!(listed_without(&evaluator, &row, &own), ABSENT);
}
