//! Runner-facing reads from real git repositories.

use std::fs;
use ccvcslib::{GitVcs, NestedPin, Revision, Vcs, VcsError};
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn nested_repository_pins_lists_gitlinks_from_the_top() {
    let tmp = TempDir::new("nested-pins");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&tmp.join("nested"));
    let id = git_out(&nested, &["rev-parse", "HEAD"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", "160000", &id, "vendor/nested"]);
    assert_eq!(
        GitVcs::default().nested_repository_pins(&repo.join("src/deep")),
        Ok(vec![NestedPin { path: "vendor/nested".into(), revision: Revision(id) }]),
    );
}

#[test]
fn uncommitted_diff_covers_head_unborn_clean_and_non_repository() {
    let tmp = TempDir::new("runner-diff");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("binary.dat"), b"before\0bytes\n").unwrap();
    git(&repo, &["add", "binary.dat"]);
    git(&repo, &["commit", "-q", "-m", "binary"]);
    git(&repo, &["config", "color.diff", "always"]);
    git(&repo, &["config", "diff.noprefix", "true"]);
    let vcs = GitVcs::default();
    assert_eq!(vcs.uncommitted_diff(&repo), Ok(Vec::new()));
    fs::write(repo.join("README.md"), "changed\n").unwrap();
    git(&repo, &["add", "README.md"]);
    fs::write(repo.join("binary.dat"), b"after\0bytes\n").unwrap();
    fs::write(repo.join("src/deep/sub/leaf.ts"), "changed too\n").unwrap();
    let diff = String::from_utf8(vcs.uncommitted_diff(&repo).unwrap()).unwrap();
    assert!(diff.starts_with("diff --git a/README.md b/README.md\n"), "{diff}");
    assert!(!diff.as_bytes().contains(&0x1b), "{diff}");
    for (path, binary) in [("README.md", false), ("binary.dat", true), ("src/deep/sub/leaf.ts", false)] {
        let section = diff.split("diff --git ")
            .find(|section| section.starts_with(&format!("a/{path} b/{path}\n")))
            .unwrap_or_else(|| panic!("missing {path} in {diff}"));
        let index = section.lines().find_map(|line| line.strip_prefix("index ")).unwrap();
        let ids = index.split_whitespace().next().unwrap();
        let (old, new) = ids.split_once("..").unwrap();
        assert!(old.len() == new.len() && old.bytes().chain(new.bytes()).all(|b| b.is_ascii_hexdigit()), "{index}");
        if binary {
            assert_eq!(old.len(), 40, "{index}");
            assert!(section.contains("GIT binary patch\n"), "{section}");
        } else {
            assert!(old.len() < 40, "{index}");
        }
    }

    let unborn = tmp.join("unborn");
    fs::create_dir(&unborn).unwrap();
    git(&unborn, &["init", "-q"]);
    fs::write(unborn.join("first"), "first\n").unwrap();
    git(&unborn, &["add", "first"]);
    let diff = String::from_utf8(vcs.uncommitted_diff(&unborn).unwrap()).unwrap();
    assert!(diff.starts_with("diff --git a/first b/first\n"), "{diff}");
    assert!(diff.contains("new file mode 100644\n"), "{diff}");
    assert!(diff.contains("+first\n"), "{diff}");
    assert!(matches!(vcs.uncommitted_diff(&tmp.path), Err(VcsError::Failed(_))));
}

#[test]
fn untracked_paths_are_relative_and_exclude_ignored_and_tracked() {
    let tmp = TempDir::new("runner-untracked");
    let repo = init_repo(&tmp.join("repo"));
    let dir = repo.join("src");
    fs::write(repo.join(".gitignore"), "*.ignored\n").unwrap();
    fs::write(dir.join("visible"), "visible\n").unwrap();
    fs::write(dir.join("hidden.ignored"), "ignored\n").unwrap();
    init_repo(&dir.join("nested"));
    assert_eq!(
        GitVcs::default().untracked_paths(&dir),
        Ok(vec!["nested/".into(), "visible".into()]),
    );
}
