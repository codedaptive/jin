//! The whole working copy's index listing from real git.

use std::fs;
use ccvcslib::{GitVcs, TrackedEntry, Vcs, WorkTreeState};
use crate::git_fixture::commit_all;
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
    let tracked = |path: &str, state| TrackedEntry { path: path.into(), state };
    let mut expected = vec![
        tracked("README.md", WorkTreeState::CheckedOut),
        tracked("conflict", WorkTreeState::CheckedOut),
        tracked("gone", WorkTreeState::Missing),
        tracked("left", WorkTreeState::LeftOut),
    ];
    #[cfg(unix)]
    if let Some(path) = unusual {
        expected.push(TrackedEntry { path, state: WorkTreeState::CheckedOut });
    }
    expected.push(tracked("src/deep/sub/leaf.ts", WorkTreeState::CheckedOut));
    assert_eq!(GitVcs::default().tracked_entries(&repo.join("src")), Ok(expected));
}
