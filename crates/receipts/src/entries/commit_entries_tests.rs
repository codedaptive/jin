use tempfile::tempdir;

use super::{commit_entries, EntriesError};
use crate::test_repo::{git, repo_with, write};
use crate::{CoverEntry, EntryContent};

/// A file as read from a commit, with `id` from `git hash-object` and no bytes.
fn file(path: &str, id: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file_with_id(false, Vec::new(), id.into()) }
}

const A: &str = "78981922613b2afb6025042ff6bd878ac1994e85";
const B: &str = "61780798228d17af2d34fce4cfbdf35556832472";
const C: &str = "f2ad6c76f0115a6ba5b00456a849810e7ec0af20";
const SECOND: &str = "e019be006cf33489e2d0177a3837a2384eddebc5";

const GITLINK: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

#[test]
fn a_commit_is_its_tree_whatever_the_folder_holds() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("src/b.rs", "b\n"), ("src/a.rs", "a\n"), ("validation/jin/unit/r.json", "{}")]);
    let first = git(dir.path(), &["rev-parse", "HEAD"]);
    write(dir.path(), "src/a.rs", "second\n");
    git(dir.path(), &["commit", "-am", "second"]);
    write(dir.path(), "src/a.rs", "unsaved edit\n");
    write(dir.path(), "src/untracked.rs", "u\n");
    assert_eq!(commit_entries(dir.path(), &first, None).unwrap(), vec![file("src/a.rs", A), file("src/b.rs", B)]);
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(commit_entries(dir.path(), &head, None).unwrap(), vec![file("src/a.rs", SECOND), file("src/b.rs", B)]);
}

#[test]
fn under_limits_the_entries() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("src/a.rs", "a\n"), ("srcx/b.rs", "b\n"), ("docs/c.md", "c\n")]);
    let under = vec!["src".to_owned(), "docs/".to_owned()];
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        commit_entries(dir.path(), &head, Some(&under)).unwrap(),
        vec![file("docs/c.md", C), file("src/a.rs", A)]
    );
}

#[test]
fn an_executable_a_link_and_a_gitlink_each_get_their_content() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "a\n")]);
    write(dir.path(), "target-text", "a.txt");
    let target_id = git(dir.path(), &["hash-object", "-w", "target-text"]);
    git(dir.path(), &["update-index", "--add", "--cacheinfo", &format!("100755,{A},executable")]);
    git(dir.path(), &["update-index", "--add", "--cacheinfo", &format!("120000,{target_id},link")]);
    git(dir.path(), &["update-index", "--add", "--cacheinfo", &format!("160000,{GITLINK},sub")]);
    git(dir.path(), &["commit", "-m", "gitlink"]);
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        commit_entries(dir.path(), &head, None).unwrap(),
        vec![
            file("a.txt", A),
            CoverEntry { path: "executable".into(), content: EntryContent::file_with_id(true, Vec::new(), A.into()) },
            CoverEntry { path: "link".into(), content: EntryContent::Link { target: "a.txt".into() } },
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
