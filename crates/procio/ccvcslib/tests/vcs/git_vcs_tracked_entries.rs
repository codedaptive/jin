//! The whole working copy's index listing from real git: each path, its kind from the index's mode, and its state.

use std::fs;
use ccvcslib::{GitVcs, RevisionEntryKind, TrackedEntry, Vcs, WorkTreeState};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn tracked_entries_gives_each_path_and_its_work_tree_state() {
    let tmp = TempDir::new("tracked-entries");
    let repo = init_repo(&tmp.join("repo"));
    for name in ["conflict", "gone", "left"] { fs::write(repo.join(name), "base\n").unwrap(); }
    #[cfg(unix)]
    let unusual = {
        use std::os::unix::ffi::OsStringExt;
        let path = std::path::PathBuf::from(std::ffi::OsString::from_vec(b"odd\xff".to_vec()));
        match fs::write(repo.join(&path), "bytes\n") {
            Ok(()) => Some(path),
            // APFS refuses a name that is not UTF-8 (EILSEQ, 92 on macOS); only that refusal leaves the case out.
            Err(err) if cfg!(target_os = "macos") && err.raw_os_error() == Some(92) => None,
            Err(err) => panic!("could not write the odd-byte file: {err}"),
        }
    };
    let base = commit_all(&repo, "base");
    fs::write(repo.join("conflict"), "ours\n").unwrap();
    let ours = commit_all(&repo, "ours");
    git(&repo, &["checkout", "-q", "--detach", &base]);
    fs::write(repo.join("conflict"), "theirs\n").unwrap();
    let theirs = commit_all(&repo, "theirs");
    git(&repo, &["read-tree", "-m", &base, &theirs, &ours]);
    git(&repo, &["update-index", "--skip-worktree", "left"]);
    fs::remove_file(repo.join("gone")).unwrap();
    let tracked = |path: &str, state| TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state };
    let mut expected = vec![
        tracked("README.md", WorkTreeState::CheckedOut),
        tracked("conflict", WorkTreeState::CheckedOut),
        tracked("gone", WorkTreeState::Missing),
        tracked("left", WorkTreeState::LeftOut),
    ];
    #[cfg(unix)]
    if let Some(path) = unusual {
        expected.push(TrackedEntry { path, kind: RevisionEntryKind::File, state: WorkTreeState::CheckedOut });
    }
    expected.push(tracked("src/deep/sub/leaf.ts", WorkTreeState::CheckedOut));
    assert_eq!(GitVcs::default().tracked_entries(&repo.join("src")), Ok(expected));
}

#[test]
fn tracked_entries_gives_each_path_the_kind_the_index_records() {
    let tmp = TempDir::new("tracked-entry-kinds");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("run.sh"), "echo run\n").unwrap();
    git(&repo, &["add", "run.sh"]);
    git(&repo, &["update-index", "--chmod=+x", "run.sh"]);
    fs::write(repo.join("link-blob"), "target").unwrap();
    let blob = git_out(&repo, &["hash-object", "-w", "link-blob"]);
    fs::remove_file(repo.join("link-blob")).unwrap();
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{blob},link")]);
    // core.symlinks=false for this one checkout only, so `link` is written as a plain file.
    git(&repo, &["-c", "core.symlinks=false", "checkout", "--", "link"]);
    assert!(fs::symlink_metadata(repo.join("link")).unwrap().file_type().is_file(), "the link is a plain file on disk");
    let commit = git_out(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{commit},sub")]);
    fs::create_dir(repo.join("sub")).unwrap();
    git(&repo, &["update-index", "--skip-worktree", "README.md"]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("README.md", repo.join("real-link")).unwrap();
        git(&repo, &["add", "real-link"]);
    }
    let entry = |path: &str, kind, state| TrackedEntry { path: path.into(), kind, state };
    let mut expected = vec![
        entry("README.md", RevisionEntryKind::File, WorkTreeState::LeftOut),
        entry("link", RevisionEntryKind::Link, WorkTreeState::CheckedOut),
    ];
    #[cfg(unix)]
    expected.push(entry("real-link", RevisionEntryKind::Link, WorkTreeState::CheckedOut));
    expected.extend([
        entry("run.sh", RevisionEntryKind::ExecutableFile, WorkTreeState::CheckedOut),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, WorkTreeState::CheckedOut),
        entry("sub", RevisionEntryKind::NestedRepository, WorkTreeState::CheckedOut),
    ]);
    assert_eq!(GitVcs::default().tracked_entries(&repo), Ok(expected));
}
