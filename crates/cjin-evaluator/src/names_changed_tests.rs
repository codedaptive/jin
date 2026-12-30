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

#[cfg(unix)]
fn outside_bad_name_is_changed(bad_name: &std::ffi::OsStr) {
    use cjin_rows::{RowSource, OUT};
    use std::time::{Duration, SystemTime};

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    std::fs::create_dir(ext.join(bad_name)).unwrap();
    let name = ext.to_str().unwrap().to_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let row = evaluator.now(OUT, &name);
    assert!(row.hash.starts_with("unreadable:names:"), "{row:?}");
    let started = SystemTime::now() + Duration::from_secs(86_400);
    assert_eq!(evaluator.changed_since(&[row], started, None), Some(name));
}

#[cfg(unix)]
#[test]
fn outside_replacement_character_folder_is_unreadable_and_changed() {
    outside_bad_name_is_changed(std::ffi::OsStr::new("x\u{fffd}"));
}

#[cfg(target_os = "linux")]
#[test]
fn outside_non_utf8_folder_is_unreadable_and_changed() {
    use std::os::unix::ffi::OsStrExt;

    outside_bad_name_is_changed(std::ffi::OsStr::from_bytes(b"x\xff"));
}
