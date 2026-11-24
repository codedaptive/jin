use tempfile::tempdir;

use super::{commit_entries, EntriesError};
use crate::test_repo::{git, repo_with, write};
use crate::{CoverEntry, EntryContent};

fn file(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() } }
}

const GITLINK: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

#[test]
fn a_commit_is_its_tree_whatever_the_folder_holds() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("src/b.rs", "b\n"), ("src/a.rs", "a\n"), ("validation/tensile/unit/r.json", "{}")]);
    let first = git(dir.path(), &["rev-parse", "HEAD"]);
    write(dir.path(), "src/a.rs", "second\n");
    git(dir.path(), &["commit", "-am", "second"]);
    write(dir.path(), "src/a.rs", "unsaved edit\n");
    write(dir.path(), "src/untracked.rs", "u\n");
    assert_eq!(commit_entries(dir.path(), &first, None).unwrap(), vec![file("src/a.rs", "a\n"), file("src/b.rs", "b\n")]);
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(commit_entries(dir.path(), &head, None).unwrap(), vec![file("src/a.rs", "second\n"), file("src/b.rs", "b\n")]);
}

#[test]
fn under_limits_the_entries() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("src/a.rs", "a\n"), ("srcx/b.rs", "b\n"), ("docs/c.md", "c\n")]);
    let under = vec!["src".to_owned(), "docs/".to_owned()];
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        commit_entries(dir.path(), &head, Some(&under)).unwrap(),
        vec![file("docs/c.md", "c\n"), file("src/a.rs", "a\n")]
    );
}

#[test]
fn a_gitlink_is_its_commit_with_nothing_uncommitted() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "a\n")]);
    git(dir.path(), &["update-index", "--add", "--cacheinfo", &format!("160000,{GITLINK},sub")]);
    git(dir.path(), &["commit", "-m", "gitlink"]);
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        commit_entries(dir.path(), &head, None).unwrap(),
        vec![
            file("a.txt", "a\n"),
            CoverEntry { path: "sub".into(), content: EntryContent::Submodule { commit: GITLINK.into(), uncommitted: Vec::new() } },
        ]
    );
}

#[test]
fn a_name_is_refused_as_a_git_error_even_one_git_resolves() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "a\n")]);
    assert!(matches!(commit_entries(dir.path(), "HEAD", None), Err(EntriesError::Git(_))));
}
