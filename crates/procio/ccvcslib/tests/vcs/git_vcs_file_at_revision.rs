//! `GitVcs::file_at_revision` against real git (Orc #9240): a file's text at a commit, the path relative to the asking
//! folder. Each "no file there" answer git gives (the revision lacks the path, the file is only on disk, the path is
//! under the asking folder's prefix twice) is None; invalid UTF-8 comes back as U+FFFD. Expected texts are the
//! fixture's (`init_repo`: README.md and src/deep/sub/leaf.ts) or written out by hand.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::test_repo::{init_repo, TempDir};
use ccvcslib::{GitVcs, Revision, Vcs};

use crate::git_fixture::{commit_all, git_out};

fn head(repo: &Path) -> Revision {
    Revision(git_out(repo, &["rev-parse", "HEAD"]))
}

fn text_at(dir: &Path, revision: &Revision, path: &str) -> Option<String> {
    GitVcs::default().file_at_revision(dir, revision, path).unwrap()
}

/// What plain git prints on stderr for `git show <revision>:./<path>` in `dir`, which must fail.
fn git_show_error(dir: &Path, revision: &Revision, path: &str) -> String {
    let out = Command::new("git")
        .args(["show", &format!("{}:./{path}", revision.0)])
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(!out.status.success(), "git show {path} succeeded in {}", dir.display());
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_committed_file_is_its_exact_text_untrimmed() {
    let tmp = TempDir::new("vcs-far-exact");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("spaced.txt"), "  first\n\nlast  \n\n").unwrap();
    let revision = Revision(commit_all(&repo, "spaced"));
    assert_eq!(text_at(&repo, &revision, "README.md").as_deref(), Some("# fixture\n"));
    assert_eq!(text_at(&repo, &revision, "spaced.txt").as_deref(), Some("  first\n\nlast  \n\n"));
}

#[test]
fn a_path_the_revision_lacks_is_none() {
    let tmp = TempDir::new("vcs-far-lacks");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(text_at(&repo, &head(&repo), "no-such-file.txt"), None);
}

#[test]
fn a_file_only_on_disk_is_none() {
    let tmp = TempDir::new("vcs-far-disk");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("untracked.txt"), "on disk only\n").unwrap();
    let revision = head(&repo);
    assert!(git_show_error(&repo, &revision, "untracked.txt").contains("exists on disk, but not in"));
    assert_eq!(text_at(&repo, &revision, "untracked.txt"), None);
}

#[test]
fn from_a_subfolder_the_path_is_relative_to_it() {
    let tmp = TempDir::new("vcs-far-sub");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/deep/leaf.ts"), "export const upper = 2;\n").unwrap();
    let revision = Revision(commit_all(&repo, "upper"));
    let deep = repo.join("src/deep");
    assert_eq!(text_at(&deep, &revision, "sub/leaf.ts").as_deref(), Some("export const leaf = 1;\n"));
    assert_eq!(text_at(&deep, &revision, "leaf.ts").as_deref(), Some("export const upper = 2;\n"));
    assert_eq!(text_at(&deep, &revision, "README.md"), None);
}

#[test]
fn a_path_under_the_asking_folders_prefix_twice_is_none() {
    let tmp = TempDir::new("vcs-far-doubled");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("deep/deep")).unwrap();
    fs::write(repo.join("deep/deep/b.txt"), "doubled\n").unwrap();
    let revision = Revision(commit_all(&repo, "doubled"));
    let deep = repo.join("deep");
    assert!(git_show_error(&deep, &revision, "b.txt").contains("exists, but not"));
    assert_eq!(text_at(&deep, &revision, "b.txt"), None);
}

#[test]
fn non_utf8_bytes_come_back_as_the_replacement_character() {
    let tmp = TempDir::new("vcs-far-utf8");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("latin1.txt"), [b'c', b'a', b'f', 0xE9, b'\n', 0xFF, 0xFE, b'!', b'\n']).unwrap();
    let revision = Revision(commit_all(&repo, "latin1"));
    assert_eq!(text_at(&repo, &revision, "latin1.txt").as_deref(), Some("caf\u{FFFD}\n\u{FFFD}\u{FFFD}!\n"));
}

#[test]
fn an_old_revision_keeps_its_old_text() {
    let tmp = TempDir::new("vcs-far-old");
    let repo = init_repo(&tmp.join("repo"));
    let old = head(&repo);
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    let new = Revision(commit_all(&repo, "changed"));
    fs::write(repo.join("README.md"), "# on disk\n").unwrap();
    assert_eq!(text_at(&repo, &old, "README.md").as_deref(), Some("# fixture\n"));
    assert_eq!(text_at(&repo, &new, "README.md").as_deref(), Some("# changed\n"));
}
