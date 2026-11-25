//! Working-tree diff bytes and untracked entries used to identify build inputs.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ccvcslib::{GitVcs, Revision, Vcs};
use crate::git_fixture::commit_all;
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn working_tree_diff_matches_git_for_clean_and_changed_trees() {
    let tmp = TempDir::new("build-diff");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("text.txt"), b"before\n").unwrap();
    fs::write(repo.join("binary.dat"), b"before\0bytes\n").unwrap();
    let id = commit_all(&repo, "base");
    let base = Revision(id.clone());
    let vcs = GitVcs::default();
    assert_eq!(vcs.working_tree_diff(&repo, &base), Ok(Vec::new()));

    fs::write(repo.join("text.txt"), b"after\n").unwrap();
    fs::write(repo.join("binary.dat"), b"after\0bytes\n").unwrap();
    fs::write(repo.join("staged.txt"), b"staged\n").unwrap();
    git(&repo, &["add", "staged.txt"]);
    fs::write(repo.join("untracked.txt"), b"untracked\n").unwrap();
    git(&repo, &["config", "diff.external", "nonexistent-external-diff"]);
    git(&repo, &["config", "color.diff", "always"]);
    let expected = Command::new("git")
        .args(["diff", "--no-ext-diff", "--binary", &id])
        .current_dir(&repo)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .output()
        .unwrap();
    assert!(expected.status.success());
    let actual = vcs.working_tree_diff(&repo, &base).unwrap();
    assert_eq!(actual, expected.stdout);
    for included in [b"text.txt".as_slice(), b"binary.dat", b"staged.txt", b"GIT binary patch"] {
        assert!(actual.windows(included.len()).any(|part| part == included));
    }
    assert!(!actual.windows(b"untracked.txt".len()).any(|part| part == b"untracked.txt"));
}

#[test]
fn untracked_entries_are_relative_ordered_and_keep_name_bytes() {
    let tmp = TempDir::new("build-untracked");
    let repo = init_repo(&tmp.join("repo"));
    let dir = repo.join("src");
    fs::write(repo.join(".gitignore"), "*.ignored\n").unwrap();
    fs::write(dir.join("tracked"), "tracked\n").unwrap();
    git(&repo, &["add", "src/tracked"]);
    fs::write(dir.join("visible"), "visible\n").unwrap();
    fs::write(dir.join("hidden.ignored"), "ignored\n").unwrap();
    init_repo(&dir.join("nested"));
    let vcs = GitVcs::default();
    let entries = vcs.untracked_entries(&dir).unwrap();
    assert_eq!(entries, vec![PathBuf::from("nested/"), PathBuf::from("visible")]);
    assert_eq!(entries[0].as_os_str(), std::ffi::OsStr::new("nested/"));

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let odd = PathBuf::from(std::ffi::OsString::from_vec(b"odd\xff".to_vec()));
        match fs::write(dir.join(&odd), "bytes\n") {
            Ok(()) => assert_eq!(
                vcs.untracked_entries(&dir),
                Ok(vec![PathBuf::from("nested/"), odd, PathBuf::from("visible")]),
            ),
            Err(err) if cfg!(target_os = "macos") && err.raw_os_error() == Some(92) => (),
            Err(err) => panic!("could not write the odd-byte file: {err}"),
        }
    }
}
