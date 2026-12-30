use super::{listed_without, outside_folders, Evaluator};
use cjin_rows::{Row, ABSENT, LIST};
use cjin_tree::CommitTree;
use std::collections::BTreeSet;

#[test]
fn unfiltered_git_listing_is_absent_after_the_trace_excludes_the_last_kept_name() {
    let paths = ["transient/out".to_owned(), "transient/__pycache__/entry.pyc".to_owned()];
    let top = tempfile::tempdir().unwrap();
    std::fs::create_dir(top.path().join("transient")).unwrap();
    let evaluator = Evaluator::with_visible(top.path(), CommitTree::from_paths(paths.iter()), &BTreeSet::new());
    let row = Row::new(LIST, "transient", ABSENT);
    let own = BTreeSet::from([top.path().join("transient/out")]);
    assert_eq!(listed_without(&evaluator, &row, &own), ABSENT);
}

#[test]
fn a_prior_filtered_absent_row_compares_equal_after_the_run_deletes_its_own_output() {
    let paths = ["transient/__pycache__/entry.pyc".to_owned()];
    let top = tempfile::tempdir().unwrap();
    std::fs::create_dir(top.path().join("transient")).unwrap();
    let evaluator = Evaluator::with_visible(top.path(), CommitTree::from_paths(paths.iter()), &BTreeSet::new());
    let row = Row::new(LIST, "transient", "-/out");
    let own = BTreeSet::from([top.path().join("transient/out")]);
    assert_eq!(listed_without(&evaluator, &row, &own), "-/out");
}

#[test]
fn outside_discovery_keeps_the_valid_folders_beside_a_bad_entry() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("x\u{fffd}")).unwrap();
    std::fs::create_dir(folder.path().join("sibling")).unwrap();
    let evaluator = Evaluator::new(folder.path());
    let found = outside_folders(&evaluator, folder.path());
    assert_eq!(found, [folder.path().to_path_buf(), folder.path().join("sibling")]);
}
