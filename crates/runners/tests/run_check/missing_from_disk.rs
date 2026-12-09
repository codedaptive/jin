//! Missing UTF-8 tracked paths are listed in tracked order, regardless of skip-worktree; non-UTF-8 paths are dropped.
//! Unix only: one case constructs a non-UTF-8 path from bytes.
#![cfg(unix)]

use super::support::{git, TempDir};
use ccvcslib::{GitVcs, TrackedEntry, Vcs};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

fn committed() -> TempDir {
    let dir = TempDir::new();
    fs::write(dir.path("a.txt"), "a\n").unwrap();
    fs::write(dir.path("b.txt"), "b\n").unwrap();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub/c.txt"), "c\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    dir
}

/// A row: name, skip-worktree paths, deleted paths, whether to add a non-UTF-8 path, and expected paths.
type Case = (&'static str, &'static [&'static str], &'static [&'static str], bool, &'static [&'static str]);

#[test]
fn missing_from_disk_lists_missing_tracked_files() {
    let cases: &[Case] = &[
        ("deleted_in_tracked_order", &[], &["sub/c.txt", "a.txt"], false, &["a.txt", "sub/c.txt"]),
        ("deleted_skip_worktree", &["b.txt"], &["b.txt"], false, &["b.txt"]),
        ("present_skip_worktree", &["b.txt"], &[], false, &[]),
        ("missing_non_utf8_is_dropped", &[], &["a.txt"], true, &["a.txt"]),
    ];
    let mut failures = Vec::new();
    for &(name, skipped, deleted, non_utf8, expected) in cases {
        let dir = committed();
        if !skipped.is_empty() {
            let mut args = vec!["update-index", "--skip-worktree", "--"];
            args.extend_from_slice(skipped);
            git(&dir, &args);
        }
        for path in deleted {
            fs::remove_file(dir.path(path)).unwrap();
        }
        let root = dir.path("");
        let mut tracked = GitVcs::default().tracked_entries(&root).unwrap();
        if non_utf8 {
            tracked.push(TrackedEntry {
                path: PathBuf::from(OsStr::from_bytes(b"bad\xff.txt")),
                kind: tracked[0].kind,
                state: tracked[0].state,
            });
        }
        let actual = runners::missing_from_disk(&root, &tracked);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
