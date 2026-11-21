use tempfile::tempdir;

use super::list_tree;
use super::test_repo::{git, repo_with};
use crate::entries::EntriesError;

#[test]
fn lists_the_whole_tree_with_modes_and_blob_ids_from_a_subfolder() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "hello\n"), ("src/b.rs", "")]);
    let entries = list_tree(&dir.path().join("src"), "HEAD").unwrap();
    let got: Vec<(&str, &str, &str)> =
        entries.iter().map(|e| (e.mode.as_str(), e.oid.as_str(), e.path.as_str())).collect();
    // The blob ids of "hello\n" and of empty content, as git defines them (SHA-1 of "blob <size>\0<bytes>").
    assert_eq!(
        got,
        vec![
            ("100644", "ce013625030ba8dba906f756967f9e9ca394464a", "a.txt"),
            ("100644", "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391", "src/b.rs"),
        ]
    );
}

#[test]
fn lists_a_named_commit_not_the_folder() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "one\n")]);
    let first = git(dir.path(), &["rev-parse", "HEAD"]);
    std::fs::write(dir.path().join("b.txt"), "two\n").unwrap();
    git(dir.path(), &["add", "b.txt"]);
    git(dir.path(), &["commit", "-m", "second"]);
    let paths: Vec<String> = list_tree(dir.path(), &first).unwrap().into_iter().map(|e| e.path).collect();
    assert_eq!(paths, vec!["a.txt".to_owned()]);
}

#[test]
fn an_unknown_rev_is_a_git_error() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "one\n")]);
    assert!(matches!(list_tree(dir.path(), "no-such-branch"), Err(EntriesError::Git(_))));
}
